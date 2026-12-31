//! The host's item side (alpha M2): each player's [`Inventory`], loot from
//! kills, item intents, and the sheet rebuilt from what is worn.
//!
//! - [`Host::reward_kill`] shares kill credit. Each nearby player gets a
//!   personal roll even when a companion finishes the kill. Coin goes into
//!   the purse and personal piles stay on the corpse until looted within
//!   [`LOOT_RANGE_M`] or the body fades after [`CORPSE_LOOT_S`].
//! - Every change to a player's things is one `ItemOp` through
//!   `Inventory::apply`; a player may only ask for the ones that move what
//!   they already have ([`player_may`]).
//! - When something worn changes, the player's fight sheet is rebuilt from the
//!   worn items (`Rules::worn_gear`) and swapped in, keeping the health share.

use super::{Event, Host, Refused};
use crate::intent::PlayerId;
use serde::{Deserialize, Serialize};
use solvane_base::flat;
use solvane_rules::inventory::{Inventory, ItemOp, Loc, Owner, Thing};
use solvane_rules::loot::{DropShare, LootSource};
use solvane_rules::save::CharacterSave;
use solvane_rules::{Rules, Sheet, UnitId};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum ItemAction {
    Wear,
    Bank,
    Loot,
}

impl ItemAction {
    pub fn of(op: &ItemOp) -> Option<Self> {
        match op {
            ItemOp::Move { from, to } if from == to => None,
            ItemOp::Equip { .. } | ItemOp::Move { to: Loc::Worn(_), .. } => Some(Self::Wear),
            ItemOp::Move { from, to } | ItemOp::Split { from, to, .. }
                if from.banked() || to.banked() => Some(Self::Bank),
            _ => None,
        }
    }
}

/// Shared transfer for loot taken from either a body or a world fixture.
/// A failed take leaves the source available. A new bag goes on the back if possible.
pub(super) fn take_loot(
    rules: &Rules,
    inventory: &mut Inventory,
    thing: Thing,
    count: u32,
) -> Result<(), solvane_rules::inventory::Refusal> {
    let done = inventory.apply(rules, ItemOp::Take { thing, count })?;
    if let Some(id) = done.added {
        inventory.wear_bag(rules, id);
    }
    Ok(())
}

/// Seeded bosses collected by one character. Mutate only via Host::loot on a successful take.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct BossRewards(BTreeSet<String>);

impl BossRewards {
    pub(super) fn from_save(save: &CharacterSave) -> Self {
        Self(save.boss_rewards.clone())
    }

    pub(super) fn write_to(&self, save: &mut CharacterSave) {
        save.boss_rewards.clone_from(&self.0);
    }
}

/// Construct only in Host::reward_kill. All consumers share the same participants.
pub(super) struct KillCredit {
    unit: UnitId,
    owner: PlayerId,
    sharers: Vec<PlayerId>,
    /// What it pays as a share of the usual (1 off the war fronts).
    pay: f32,
}

impl KillCredit {
    pub(super) fn pay(&self) -> f32 {
        self.pay
    }

    pub(super) fn unit(&self) -> UnitId {
        self.unit
    }

    pub(super) fn owner(&self) -> PlayerId {
        self.owner
    }

    pub(super) fn sharers(&self) -> &[PlayerId] {
        &self.sharers
    }
}

/// How close a player must stand to loot a corpse, metres.
pub const LOOT_RANGE_M: f32 = 5.0;

/// A corpse that still holds loot stays this long before it fades, seconds.
pub const CORPSE_LOOT_S: f32 = 120.0;
/// Seconds one with a door's key on it stays: long enough to come back for it from the door.
pub const CORPSE_KEY_S: f32 = 900.0;

/// What a kill left on its corpse for one player.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Corpse {
    /// Whose loot it is (personal loot, `loot.json` → `co_op`).
    pub owner: PlayerId,
    /// Things and how many of each.
    pub things: Vec<(Thing, u32)>,
}

/// How long a body with these piles on it stays (s).
pub(super) fn lies_s(piles: &[Corpse]) -> f32 {
    if key_on(piles).is_some() { CORPSE_KEY_S } else { CORPSE_LOOT_S }
}

/// The door's key among these piles, and whose pile it is in first.
pub(super) fn key_on(piles: &[Corpse]) -> Option<(PlayerId, solvane_rules::inventory::Goods)> {
    piles.iter().find_map(|c| c.things.iter().find_map(|(t, _)| Some((c.owner, super::mechanisms::door_key(t)?.clone()))))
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

/// A player's starting things for `class` at `level`: at the start level a new
/// character's plain weapon; above it a kit rolled for them (Uncommon, the gear
/// the simulator balances against), worn. Same seed, same kit.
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
    // A player at the start level has what a new character has: a plain weapon.
    if level <= rules.character.start.level {
        return Inventory::new_character(rules, owner, base, seed).map_err(|e| e.to_string());
    }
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
    // Class utilities the game carries out (Spirit of the Wolf, Gate...).
    rules
        .add_utilities(&mut s, &inv.owner.class, inv.owner.level)
        .map_err(|e| e.to_string())?;
    // Abilities and utilities not yet learned from a hall master stay off the sheet.
    s.abilities.retain(|a| !kit.untrained.contains(&a.id));
    if let Some(path) = kit.mastery() {
        rules.apply_mastery(&mut s, &inv.owner.class, path).map_err(|e| e.to_string())?;
    }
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
        if inv.is_upgrade(rules, item) {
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

    /// One entry per personal pile. A single body can hold several. One that
    /// was raised keeps its things until it lies there again.
    pub fn corpses(&self) -> impl Iterator<Item = (UnitId, &Corpse)> {
        self.corpses
            .iter()
            .filter(|(u, _)| !self.walks_again(**u))
            .flat_map(|(u, piles)| piles.iter().map(move |c| (*u, c)))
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
        self.corpses()
            .filter(|(_, c)| c.owner == who)
            .filter_map(|(u, _)| self.mobs.get(&u).map(|m| (u, flat::dist(m.feet, p.feet))))
            .filter(|(_, d)| *d <= LOOT_RANGE_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(u, _)| u)
    }

    /// Whose loot the kill of `unit` is: the player who killed it (or a
    /// pet's owner, or whoever it hated most).
    fn loot_owner(&self, unit: UnitId, killer: UnitId) -> Option<PlayerId> {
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

    /// The players `unit` was angry at, for what they or their pets did.
    pub(super) fn fought(&self, unit: UnitId) -> BTreeSet<PlayerId> {
        (self.fight.unit(unit).threats())
            .filter(|(_, threat)| *threat > 0.0)
            .filter_map(|(by, _)| self.player_of(self.fight.unit(by).owner().unwrap_or(by)))
            .collect()
    }

    /// Resolve player involvement and XP range once for all kill credit.
    pub(super) fn reward_kill(&mut self, unit: UnitId, killer: UnitId) {
        // One that was raised has been paid for.
        if self.fight.raised(unit) {
            return;
        }
        let pay = self.front_fall(unit).min(self.side_fall(unit, killer));
        if pay <= 0.0 {
            return;
        }
        let Some(m) = self.mobs.get(&unit) else {
            return;
        };
        let Some(owner) = self.loot_owner(unit, killer) else {
            return;
        };
        let range = self.rules.session.xp.range;
        let fought = self.fought(unit);
        let sharers: Vec<_> = self
            .players
            .iter()
            .filter(|(who, p)| {
                // Shot from a stair or a ledge, it is still theirs. Only who
                // had no hand in it must stand on its floor.
                let hand = **who == owner || fought.contains(who);
                p.dead_since.is_none()
                    && (hand || solvane_rules::fight::same_floor(p.feet, m.feet))
                    && flat::dist(p.feet, m.feet) <= range
            })
            .map(|(who, _)| *who)
            .collect();
        let credit = KillCredit {
            unit,
            owner,
            sharers,
            pay,
        };
        self.drop_progress_key(unit, owner);
        self.roll_loot(&credit);
        self.lay_belt_key(&credit);
        self.kill_xp(&credit);
        self.kill_standing(&credit);
        self.quest_kill(&credit);
    }

    fn roll_loot(&mut self, credit: &KillCredit) {
        let (unit, owner, sharers) = (credit.unit(), credit.owner(), credit.sharers());
        let m = &self.mobs[&unit];
        let mut ctx = match self.rules.drop_context(&m.creature, m.level, m.underground) {
            Ok(ctx) => ctx,
            Err(e) => {
                crate::glog!("solvane: {} left no loot: {e}", m.creature);
                return;
            }
        };
        let creature = m.creature.clone();
        // A veteran: its rank's drops, and a keepsake named for it.
        if let Some(seed) = m.veteran {
            match self.rules.creature(&creature).and_then(|c| {
                let family = c.family.clone();
                Ok((self.rules.veteran_name(&family, seed)?.owner, family))
            }) {
                Ok((owner, family)) => ctx.veteran(&family, &owner),
                Err(e) => crate::glog!("solvane: veteran loot: {e}"),
            }
        }
        // Same game seed, same kill tick, same mob: same drop (replays, co-op).
        let seed = self
            .loot_seed
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add(self.tick.wrapping_mul(1_000_003))
            .wrapping_add(unit as u64);
        ctx.carried = self.carried(unit);
        self.lay_down_arms(unit);
        // One who is back within the minute has something on it only so often,
        // but always what one saw in its hand. A veteran is never without its magic.
        let nothing_else = ctx.rank != solvane_rules::data::Rank::Veteran
            && engine::rng::unit_of_u64(engine::rng::mix64(seed ^ 0xF407)) >= credit.pay();
        let bonus = !ctx.seeded_pool.is_empty();
        let others = sharers.iter().copied().filter(|&w| w != owner);
        for who in std::iter::once(owner).chain(others) {
            let kit = &self.players[&who].kit;
            ctx.first_kill = bonus && !kit.boss_rewards.0.contains(&creature);
            // Independent streams for the party, without changing the owner's
            // ordinary coin, gear or trophies when someone joins.
            ctx.looter_class = Some(kit.class.clone());
            ctx.share = if who == owner && !sharers.contains(&who) {
                DropShare::OrdinaryOnly
            } else {
                DropShare::Both
            };
            let personal = if who == owner {
                seed
            } else {
                engine::rng::mix64(seed ^ ((u64::from(who.0) + 1) << 48))
            };
            let loot = match nothing_else {
                true => Ok(solvane_rules::Drop::of(ctx.carried.iter().cloned().collect())),
                false => self.rules.loot(&LootSource::Kill(&ctx), personal),
            };
            match loot {
                Ok(drop) => self.leave_loot(
                    unit,
                    who,
                    drop,
                    &ctx.family,
                    (who == owner && sharers.contains(&who)).then_some(&creature),
                ),
                Err(e) => crate::glog!("solvane: {creature}'s loot for player {}: {e}", who.0),
            }
        }
    }

    /// Gives `who` a bag found on a body (the items demo, which shows a bag
    /// open; a player never asks for one). It goes onto the back when a bag
    /// slot is free.
    pub fn grant_bag(&mut self, who: PlayerId, bag: solvane_rules::inventory::BagDef) {
        if let Some(p) = self.players.get_mut(&who) {
            let taken = p.inventory.apply(
                self.rules,
                ItemOp::Take {
                    thing: Thing::Bag(bag),
                    count: 1,
                },
            );
            if let Ok(Some(id)) = taken.map(|d| d.added) {
                p.inventory.wear_bag(self.rules, id);
            }
        }
    }

    fn leave_loot(
        &mut self,
        unit: UnitId,
        who: PlayerId,
        drop: solvane_rules::Drop,
        family: &str,
        quest_target: Option<&str>,
    ) {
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
        // Only the ordinary owner has quest items on the body. Other
        // participants still receive theirs through quest_kill.
        let trophies = drop
            .trophies
            .into_iter()
            .map(|v| self.rules.trophy(family, v));
        let quests = quest_target
            .into_iter()
            .flat_map(|id| self.quest_drops(who, unit, id));
        things.extend(drop.bags.into_iter().map(|b| (Thing::Bag(b), 1)));
        let runes = drop.runes.into_iter();
        for g in trophies.chain(runes).chain(quests) {
            let t = Thing::Goods(g);
            match things.iter_mut().find(|(x, _)| *x == t) {
                Some((_, n)) => *n += 1,
                None => things.push((t, 1)),
            }
        }
        self.put_loot(unit, who, things);
    }

    pub(super) fn put_loot(&mut self, unit: UnitId, who: PlayerId, things: Vec<(Thing, u32)>) {
        if !things.is_empty() {
            let piles = self.corpses.entry(unit).or_default();
            if let Some(pile) = piles.iter_mut().find(|c| c.owner == who) {
                pile.things.extend(things);
                return;
            }
            let best = things
                .iter()
                .filter_map(|(t, _)| match t {
                    Thing::Gear(g) => Some(g.rarity),
                    Thing::Bag(b) => b.rarity,
                    Thing::Goods(_) => None,
                })
                .max();
            piles.push(Corpse { owner: who, things });
            self.emit(Event::LootReady {
                who,
                corpse: unit,
                best,
            });
        }
    }

    /// `who` takes loot from `corpse`: one thing, or everything that fits.
    pub(super) fn loot(&mut self, who: PlayerId, corpse: UnitId, index: Option<usize>) {
        let Some(piles) = self.corpses.get(&corpse).filter(|_| !self.walks_again(corpse)) else {
            return self.emit(Event::Refused {
                who,
                why: Refused::NothingToLoot,
            });
        };
        let (Some(p), Some(m)) = (self.players.get(&who), self.mobs.get(&corpse)) else {
            return;
        };
        let Some(c) = piles.iter().find(|c| c.owner == who) else {
            return self.emit(Event::Refused {
                who,
                why: Refused::NotYours,
            });
        };
        if flat::dist(p.feet, m.feet) > LOOT_RANGE_M {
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
        let mut keys = vec![];
        let things = c.things.clone();
        let p = self.players.get_mut(&who).expect("checked");
        for (i, (thing, n)) in things.into_iter().enumerate() {
            if !picks.contains(&i) {
                left.push((thing, n));
                continue;
            }
            if let Some(key) = super::mechanisms::door_key(&thing) {
                keys.push(key.clone());
                continue;
            }
            let name = thing.name().to_string();
            match take_loot(self.rules, &mut p.inventory, thing.clone(), n) {
                Ok(()) => {
                    // A full bag, a disconnect or a fading corpse must never
                    // consume the first reward. Only a successful transfer does.
                    if m.boss && thing.gear().is_some_and(|item| item.seeded.is_some()) {
                        p.kit.boss_rewards.0.insert(m.creature.clone());
                    }
                    taken.push(if n > 1 { format!("{name} ×{n}") } else { name });
                }
                Err(r) => {
                    refusal = Some(r);
                    left.push((thing, n));
                }
            }
        }
        if !taken.is_empty() {
            self.emit(Event::ItemHandled { who, action: ItemAction::Loot });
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
        let piles = self.corpses.get_mut(&corpse).expect("checked above");
        if left.is_empty() {
            piles.retain(|c| c.owner != who);
            if piles.is_empty() {
                self.corpses.remove(&corpse);
                self.emit(Event::LootEmpty { corpse });
            }
        } else if let Some(c) = piles.iter_mut().find(|c| c.owner == who) {
            c.things = left;
        }
        for key in keys {
            self.key_taken(who, key);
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
        let action = ItemAction::of(&op);
        match p.inventory.apply(self.rules, op) {
            Ok(done) => {
                if let Some(action) = action {
                    self.emit(Event::ItemHandled { who, action });
                }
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
            Ok(sheet) => self.install_sheet(who, sheet),
            Err(e) => crate::glog!("solvane: cannot rebuild the sheet: {e}"),
        }
    }

    /// Install a checked refit, preserving health, resource shares and living summons.
    pub(super) fn install_sheet(&mut self, who: PlayerId, sheet: Sheet) {
        self.fight.set_sheet(self.players[&who].unit, sheet);
        self.settle_bars(who);
        self.emit(Event::Equipped { who });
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
    
    

    use solvane_rules::test_rules as rules;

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
    fn encounter_location_overrides_the_first_listed_habitat() {
        let r = rules();
        // The scout lists an outdoor zone first, the wolf a dungeon.
        for id in ["redjaw_scout", "grey_wolf"] {
            for underground in [false, true] {
                let ctx = r.drop_context(id, 10, underground).unwrap();
                assert_eq!(ctx.dungeon, underground);
                assert_eq!(ctx.region.as_deref(), Some("veridia"));
            }
        }
    }

    #[test]
    fn malrik_feast_drops_both_identities_and_pays_each_participant() {
        let r = rules();
        let ctx = r.drop_context("steward_malrik", 20, true).unwrap();
        assert_eq!(ctx.seeded_pool, ["malrik_dirk", "malrik_signet"]);
        keep_rewards("steward_malrik", 20);
    }

    #[test]
    fn isolde_pendant_and_court_standing_reach_each_participant() {
        let r = rules();
        let ctx = r.drop_context("lady_isolde", 23, true).unwrap();
        assert_eq!(ctx.seeded_pool, ["isolde_pendant"]);
        assert_eq!(ctx.family, "spectral");
        assert_eq!(ctx.lineage.as_deref(), Some("hollowed_dead"));
        let pendant = r.loot(&LootSource::Seeded { id: "isolde_pendant" }, 17).and_then(|d| d.one()).unwrap();
        assert_eq!(pendant.aspect.as_deref(), Some("isolde_hush"));
        keep_rewards("lady_isolde", 23);
    }

    #[test]
    fn vane_pays_each_participant_and_both_relics_can_drop_again() {
        let r = rules();
        let mut ctx = r.drop_context("baron_aldric_vane", 26, true).unwrap();
        assert_eq!(ctx.seeded_pool, ["vane_claymore", "vane_tome"]);
        assert_eq!(ctx.lineage.as_deref(), Some("hollowed_dead"));
        keep_rewards("baron_aldric_vane", 26);
        ctx.share = DropShare::SeededOnly;
        let mut rolls = BTreeSet::new();
        for seed in 0..64 {
            let drop = r.loot(&LootSource::Kill(&ctx), seed).unwrap();
            assert!(drop.items.len() <= 1);
            rolls.insert(drop.items.first().map(|item| {
                assert!(!item.affixes.is_empty());
                item.seeded.clone().unwrap()
            }));
        }
        assert!(rolls.contains(&None));
        for id in ctx.seeded_pool {
            assert!(rolls.contains(&Some(id)));
        }
    }

    #[test]
    fn vane_flare_respects_each_pier_and_feeds_only_once_on_exposed_players() {
        use crate::host::BuiltCover;
        use engine::settlement::solids::SolidBox;
        use solvane_rules::fight::{Cause, FightEvent, Refused as CastRefusal};
        let flare = "soul_heart_flare";
        for (side, exposed) in [(1., 0), (-1., 2)] {
            let mut h = Host::new(rules(), OpenGround, "Vault", vec![]);
            h.install_built_cover(BuiltCover::new(
                vec![SolidBox {
                    center: [side * 3.8, 2., 4.],
                    half: [0.6, 2., 0.6],
                    yaw_deg: 0.,
                    pitch_deg: 0.,
                }],
                0.,
            ));
            let who = h.join("Ash", [0., 0., 6.], 0.);
            let mark = h.player(who).unwrap().unit;
            for x in 0..exposed {
                h.join("Guest", [-(x as f32), 0., 6.], 0.);
            }
            let boss = h.spawn_mob("baron_aldric_vane", 26, [0.; 3], 0., 0, 0).unwrap();
            h.fight.enable_events();
            h.fight.set_controlled(boss, true);
            h.fight.revive(boss, 0.5);
            assert_eq!(
                h.fight.use_ability(boss, flare, Some(mark)),
                Err(CastRefusal::Requirement)
            );
            h.fight.harm(boss, 1., Cause::Swing);
            h.fight.use_ability(boss, flare, Some(mark)).unwrap();
            let (_, _, _, windup) = h.fight.unit(boss).cast_bar(h.fight.time()).unwrap();
            assert!(windup >= 2.5);
            stand(&mut h, who, [side as f32 * 5.7, 0., 6.]);
            assert!(!h.fight.sees(boss, mark));
            while h.fight.time() < windup + 0.05 {
                h.fight.step();
            }
            // A legal spell can be resisted. There must be no roll at all for Ash.
            let mut rolls = 0;
            let mut buffs = 0;
            for event in h.fight.take_events() {
                match event {
                    FightEvent::Hit { target, cause: Cause::Ability(id), .. }
                    | FightEvent::Missed { target, cause: Cause::Ability(id), .. } if id == flare => {
                        assert_ne!(target, mark);
                        rolls += 1;
                    }
                    FightEvent::StatusOn { unit, status, .. } if status == "heart_flare" => {
                        assert_eq!(unit, boss);
                        assert_eq!(rolls, exposed);
                        buffs += 1;
                    }
                    _ => {}
                }
            }
            assert_eq!(rolls, exposed);
            assert_eq!(buffs, i32::from(exposed != 0));
            assert!(h.fight.unit(boss).cooldown_left(flare, h.fight.time()) > 0.);
            h.fight.reset(boss);
            assert!(h.fight.status_remaining(boss, "heart_flare").is_none());
            assert_eq!(h.fight.unit(boss).cooldown_left(flare, h.fight.time()), 0.);
        }
    }

    #[test]
    fn corvus_tests_the_player_at_release_not_when_the_censer_rises() {
        check_pulse(
            "apothecary_general_corvus",
            28,
            "blight_mist",
            "blight_mist",
        );
    }

    #[test]
    fn matron_plague_can_be_dodged_and_each_guest_gets_a_wearable_girdle() {
        let id = "blight_swollen_matron";
        let r = rules();
        let sheet = r.boss_sheet(id, "normal").unwrap();
        assert_eq!(sheet.level, 31);
        let burst = sheet
            .abilities
            .iter()
            .find(|a| a.id == "plague_burst")
            .unwrap();
        assert!(burst.dodgeable && burst.spell && burst.cast >= 2.);
        let plague = &burst.effects.statuses[0];
        assert_eq!(plague.id, "matron_plague");
        assert!(plague.tags.iter().any(|tag| tag == "disease"));
        assert!(plague.max_stacks == 2 && plague.duration > burst.cooldown + burst.cast);
        check_pulse(id, sheet.level, &burst.id, &plague.id);

        let ctx = r.drop_context(id, sheet.level, false).unwrap();
        assert_eq!(ctx.seeded_pool, ["matron_girdle"]);
        let girdle = r.loot(&LootSource::Seeded { id: &ctx.seeded_pool[0] }, 17).and_then(|d| d.one()).unwrap();
        assert_eq!(girdle.aspect.as_deref(), Some("matron_suture"));
        let base = r.base(&girdle.base).unwrap();
        assert!(r.classes.keys().all(|c| r.can_use(c, base).unwrap()));
        boss_rewards(
            id,
            sheet.level,
            ["quarantine_wardens", "order_of_the_silver_beak"],
        );
    }

    fn check_pulse(creature: &str, level: u32, ability: &str, effect: &str) {
        use solvane_rules::fight::{Cause, FightEvent};

        let mut h = Host::new(rules(), OpenGround, "Abbey", vec![]);
        let runner = h.join("Ash", [5., 0., 0.], 0.);
        let linger = h.join("Rowan", [5., 0., 1.], 0.);
        let mark = h.player(runner).unwrap().unit;
        let exposed = h.player(linger).unwrap().unit;
        let boss = h
            .spawn_mob(creature, level, [0.; 3], 0., usize::MAX, 0)
            .unwrap();
        h.fight.set_controlled(boss, true);
        h.fight.enable_events();
        h.fight.use_ability(boss, ability, Some(mark)).unwrap();
        let (cast, _, _, windup) = h.fight.unit(boss).cast_bar(h.fight.time()).unwrap();
        assert_eq!(cast.caster_pulse().unwrap().radius, 8.);
        stand(&mut h, runner, [9., 0., 0.]);
        while h.fight.time() < windup + 0.05 {
            h.fight.step();
        }
        assert!(h.fight.status_remaining(mark, effect).is_none());
        // The player who stayed may resist, but only that player faces a roll.
        let rolls: Vec<_> = h
            .fight
            .take_events()
            .into_iter()
            .filter_map(|event| match event {
                FightEvent::StatusOn { unit, status, .. } if status == effect => Some(unit),
                FightEvent::Missed {
                    target,
                    cause: Cause::Ability(id),
                    ..
                } if id == ability => Some(target),
                _ => None,
            })
            .collect();
        assert_eq!(rolls, [exposed]);
    }

    #[test]
    fn abbot_prays_and_leaves_a_personal_lantern_or_crozier() {
        let id = "abbot_veyn";
        let r = rules();
        let sheet = r.boss_sheet(id, "normal").unwrap();
        assert_eq!(sheet.level, 34);
        assert!(sheet
            .rotation
            .iter()
            .all(|step| { sheet.abilities.iter().any(|a| a.id == step.ability) }));
        for spell in ["false_prayer", "necrotic_plague"] {
            let ab = sheet.abilities.iter().find(|a| a.id == spell).unwrap();
            assert!(ab.spell && ab.cast >= 2.);
        }
        let ctx = r.drop_context(id, sheet.level, true).unwrap();
        assert_eq!(ctx.seeded_pool, ["veyn_lantern", "veyn_crozier"]);
        for (i, base) in ["oil_lantern", "staff"].into_iter().enumerate() {
            assert_eq!(r.loot(&LootSource::Seeded { id: &ctx.seeded_pool[i] }, 17).and_then(|d| d.one()).unwrap().base, base);
        }
        boss_rewards(
            id,
            sheet.level,
            ["quarantine_wardens", "order_of_the_silver_beak"],
        );
    }

    #[test]
    fn corvus_censer_and_personal_relics_use_the_boss_sheet() {
        let id = "apothecary_general_corvus";
        let r = rules();
        let sheet = r.boss_sheet(id, "normal").unwrap();
        assert_eq!(sheet.level, 28);
        let mut moves = sheet.rotation.iter().map(|step| {
            sheet
                .abilities
                .iter()
                .find(|a| a.id == step.ability)
                .unwrap()
        });
        let mist = moves.next().unwrap();
        assert_eq!(mist.id, "blight_mist");
        assert!(mist.dodgeable && mist.spell && mist.cast >= 1.5);
        assert_eq!(mist.caster_pulse().unwrap().radius, 8.);
        assert!(moves
            .map(|a| a.id.as_str())
            .eq(["leech_gas", "cauterizing_grenade"]));
        let ctx = r.drop_context(id, sheet.level, false).unwrap();
        assert_eq!(ctx.seeded_pool, ["corvus_mask", "corvus_vial"]);
        boss_rewards(
            id,
            sheet.level,
            ["quarantine_wardens", "order_of_the_silver_beak"],
        );
    }

    fn keep_rewards(creature: &str, level: u32) {
        boss_rewards(
            creature,
            level,
            ["order_of_the_dawnwarden", "valenport_guard"],
        );
    }

    fn boss_rewards(creature: &str, level: u32, allies: [&str; 2]) {
        let r = rules();
        let ctx = r.drop_context(creature, level, true).unwrap();
        for (id, name) in ctx
            .seeded_pool
            .iter()
            .zip(&r.boss(creature).unwrap().relic_templates)
        {
            let item = r.loot(&LootSource::Seeded { id }, 17).and_then(|d| d.one()).unwrap();
            assert!(item.name.starts_with(name.as_str()));
            assert!(item.aspect.is_some());
        }
        let mut h = Host::new(r, OpenGround, "Dungeon", vec![]);
        let owner = h.join("Ash", [0.; 3], 0.);
        let guest = h.join("Ember", [1., 0., 0.], 0.);
        let before = |h: &Host| {
            [allies[0], allies[1], "order_of_the_weeping_censer"].map(|f| h.standing_of(guest, f))
        };
        let old = before(&h);
        let boss = h
            .spawn_mob(creature, level, [0.; 3], 0., usize::MAX, 0)
            .unwrap();
        h.reward_kill(boss, h.player(owner).unwrap().unit);
        let new = before(&h);
        assert!(new[0] > old[0] && new[1] > old[1] && new[2] < old[2]);
        for who in [owner, guest] {
            let (_, pile) = h
                .corpses()
                .find(|(u, c)| *u == boss && c.owner == who)
                .unwrap();
            let count = pile
                .things
                .iter()
                .filter(|(t, _)| {
                    t.gear()
                        .and_then(|g| g.seeded.as_ref())
                        .is_some_and(|id| ctx.seeded_pool.contains(id))
                })
                .count();
            assert_eq!(count, 1);
        }
    }

    #[test]
    fn malrik_can_be_dodged_behind_the_table_without_an_immediate_recast() {
        use crate::host::BuiltCover;
        use engine::settlement::solids::SolidBox;
        use solvane_rules::fight::FightEvent;
        for action in ["stand", "hide", "reset"] {
            let mut h = Host::new(rules(), OpenGround, "Hall", vec![]);
            let seat = [0., 0., 37.];
            // Use the real Host sight path through a tall table centrepiece.
            h.install_built_cover(BuiltCover::new(
                vec![SolidBox {
                    center: [0., 1.075, 30.5],
                    half: [0.55, 1.075, 0.5],
                    yaw_deg: 0.,
                    pitch_deg: 0.,
                }],
                0.,
            ));
            let who = h.join("Ember", [-4.2, 0., 27.], 0.);
            let target = h.player(who).unwrap().unit;
            let boss = h
                .spawn_mob("steward_malrik", 20, seat, 180., usize::MAX, 0)
                .unwrap();
            h.fight.set_controlled(boss, true);
            h.fight.enable_events();
            h.fight
                .use_ability(boss, "dancing_knives", Some(target))
                .unwrap();
            let (ability, _, _, duration) = h.fight.unit(boss).cast_bar(h.fight.time()).unwrap();
            assert_eq!(ability.name, "Dancing Silver Knives");
            assert!(duration >= 1.8);
            match action {
                "hide" => {
                    stand(&mut h, who, [0., 0., 27.]);
                    assert!(!h.fight.sees(boss, target));
                }
                "reset" => h.fight.reset(boss),
                _ => {}
            }
            while h.fight.time() < duration + 0.05 {
                h.fight.step();
            }
            let events = h.fight.take_events();
            let used = events.iter().any(|e| {
                matches!(e, FightEvent::Used {
                    unit, ability, .. } if *unit == boss && ability == "dancing_knives"
                )
            });
            assert_eq!(used, action == "stand");
            assert_eq!(
                events.iter().any(|e| matches!(e, FightEvent::CastStopped {
                    unit, .. } if *unit == boss
                )),
                !used
            );
            let remaining = h
                .fight
                .unit(boss)
                .cooldown_left("dancing_knives", h.fight.time());
            assert_eq!(remaining > 12., action != "reset");
        }
    }

    #[test]
    fn nearby_recruit_shares_kills_and_a_distant_one_does_not() {
        let r = rules();
        let mut h = Host::new(r, OpenGround, "Hollow", vec![]);
        let hero = h.join("Ash", [0.; 3], 0.);
        let near = h.join("Bram", [1., 0., 0.], 0.);
        let far = h.join("Orin", [r.session.xp.range + 1., 0., 0.], 0.);
        h.mark_companion(near);
        h.mark_companion(far);
        let level = h.player(hero).unwrap().kit.level;
        let mob = h
            .spawn_mob("redjaw_scout", level, [0.; 3], 0., usize::MAX, 0)
            .unwrap();
        let expected = r
            .kill_shares(level, h.mob(mob).unwrap().rank, &[level, level])
            .unwrap();
        let before = |h: &Host, id| h.player(id).unwrap().kit.xp;
        let start = [hero, near, far].map(|id| before(&h, id));
        h.reward_kill(mob, h.player(near).unwrap().unit);
        assert!(expected[0] > 0.);
        for (i, id) in [hero, near, far].into_iter().enumerate() {
            assert_eq!(
                before(&h, id) - start[i],
                expected.get(i).copied().unwrap_or_default()
            );
        }
    }

    #[test]
    fn a_kill_from_a_stair_counts_for_who_fought_and_not_for_who_stood_by() {
        let r = rules();
        let mut h = Host::new(r, OpenGround, "Gallery", vec![]);
        h.set_quests(solvane_rules::quests::QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), r).unwrap().into());
        let up = 6.;
        let archer = h.join("Ash", [8., up, 0.], 0.);
        let healer = h.join("Bram", [9., up, 0.], 0.);
        let idler = h.join("Orin", [10., up, 0.], 0.);
        let all = [archer, healer, idler];
        for who in all {
            h.demo_quest(who, "forty_rivets", vec![]);
        }
        let drake = h.spawn_mob("canyon_drake_hatchling", 5, [0.; 3], 0., usize::MAX, 0).unwrap();
        let (shot, mend) = (h.player(archer).unwrap().unit, h.player(healer).unwrap().unit);
        h.fight.set_threat(drake, mend, 5.);
        let xp = all.map(|w| h.player(w).unwrap().kit.xp);
        h.reward_kill(drake, shot);
        let have = all.map(|w| h.player(w).unwrap().kit.quests.active["forty_rivets"].have);
        assert_eq!(have, [1, 1, 0]);
        let paid = all.map(|w| h.player(w).unwrap().kit.xp).iter().zip(xp).map(|(now, was)| *now > was).collect::<Vec<_>>();
        assert_eq!(paid, [true, true, false]);
    }

    #[test]
    fn spider_clear_leaves_personal_loot_after_the_finisher_takes_theirs() {
        use crate::loot_click::{Clicked, LootClick};
        let r = rules();
        let mut h = Host::new(r, OpenGround, "Hollow", vec![]);
        let hero = h.join("Ash", [0.; 3], 0.);
        let friend = h.join("Bram", [1., 0., 0.], 0.);
        let far = h.join("Orin", [r.session.xp.range + 1., 0., 0.], 0.);
        let mut silk = 0;
        for id in ["web_spinner", "tunnel_weaver", "web_spinner", "deep_web"] {
            let body = h.spawn_mob(id, 4, [0.; 3], 0., usize::MAX, 0).unwrap();
            h.mobs.get_mut(&body).unwrap().underground = true;
            h.reward_kill(body, h.player(friend).unwrap().unit);
            h.fight.lay_dead(body);
            assert!(crate::item_view::loot(&h, far, &crate::loot_click::LootFrom::Corpse(body)).is_none());
            h.loot(friend, body, None);
            if id == "deep_web" {
                assert!(h.corpses().any(|(u, c)| u == body && c.owner == hero
                    && c.things.iter().any(|(t, _)| t.gear().is_some())));
            } else if h.corpses().any(|(u, c)| u == body && c.owner == hero &&
                c.things.iter().any(|(t, _)| matches!(t, Thing::Goods(g) if g.name == "Spider Silk"))) {
                silk += 1;
            }
            if crate::item_view::loot(&h, hero, &crate::loot_click::LootFrom::Corpse(body)).is_some() {
                assert_eq!(LootClick::default().corpse(&h, hero, body), Clicked::Opened);
                h.loot(hero, body, None);
                assert!(crate::item_view::loot(&h, hero, &crate::loot_click::LootFrom::Corpse(body)).is_none());
            }
        }
        assert!(silk > 0);
    }

    fn ironmaw(h: &mut Host, killer: PlayerId) -> UnitId {
        let u = h
            .spawn_mob("war_chief_ironmaw", 16, [0.0; 3], 0.0, usize::MAX, 0)
            .unwrap();
        h.reward_kill(u, h.player(killer).unwrap().unit);
        u
    }

    fn sword(h: &Host, who: PlayerId, u: UnitId) -> Option<usize> {
        let (_, pile) = h.corpses().find(|(body, c)| *body == u && c.owner == who)?;
        pile.things.iter().position(|(t, _)| {
            t.gear().and_then(|g| g.seeded.as_deref()) == Some("ironmaw_greatsword")
        })
    }

    #[test]
    fn ironmaw_personal_claims_survive_guest_sync_and_reload() {
        use crate::host::Publisher;
        use crate::loot_click::{Clicked, LootClick};
        let r = rules();
        let save = CharacterSave::from_json(
            include_str!("../../rules/tests/fixtures/character_format1.json"),
            "test",
        )
        .unwrap();
        let mut h = Host::new(r, OpenGround, "Warrens", vec![]);
        let owner = h.join("Ava", [0.0; 3], 0.0);
        let guest = h.join_saved(&save, [0.0; 3], 0.0).unwrap();
        let edge = h.join("Ben", [r.session.xp.range, 0.0, 0.0], 0.0);
        let away = h.join("Cal", [r.session.xp.range + 1.0, 0.0, 0.0], 0.0);
        let u = ironmaw(&mut h, owner);
        h.mobs.get_mut(&u).unwrap().dead_since = Some(0.0);
        for w in [owner, guest, edge] {
            assert!(sword(&h, w, u).is_some());
        }
        assert!(sword(&h, away, u).is_none());
        assert!(h.inventory(guest).unwrap().coin() > save.inventory.coin());
        let (_, pile) = h.corpses().find(|(_, c)| c.owner == guest).unwrap();
        assert!(pile.things.iter().any(|(t, _)| t.gear().is_some_and(|g| g.seeded.is_none())));
        // Someone who missed credit cannot take a pile by stepping closer.
        stand(&mut h, away, [0.0; 3]);
        h.loot(away, u, None);
        assert!(h.take_events().iter().any(|e| matches!(
            e.event, Event::Refused { who, why: Refused::NotYours } if who == away
        )));
        // One body, two independent UI claims. Leaving drops only Ben's.
        assert!(h.leave(edge));
        assert!(sword(&h, edge, u).is_none());
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.0);
        let mut copy =
            Host::from_snapshot(r, OpenGround, "Warrens", vec![], None, &snap, guest).unwrap();
        assert_eq!(
            LootClick::default().corpse(&copy, guest, u),
            Clicked::Opened
        );
        h.apply_intent(
            guest,
            Intent::Loot {
                corpse: u as u32,
                index: None,
            },
        );
        copy.apply_tick(&publisher.tick(&h, &[], 0.0), guest)
            .unwrap();
        assert!(sword(&copy, guest, u).is_none());
        assert!(sword(&copy, owner, u).is_some());
        let saved = copy
            .character_save(guest, &save, "Veridia", "Warrens", 1.0, 1, "test")
            .unwrap();
        let saved = CharacterSave::from_json(&saved.to_json(), "test").unwrap();
        assert!(saved.boss_rewards.contains("war_chief_ironmaw"));
        assert!(h.player(owner).unwrap().kit.boss_rewards.0.is_empty());
        // The guest is now the host in another world. Repeat rolls can
        // miss or hit. They must replay exactly with the same seed.
        let replay = || {
            let mut other = Host::new(r, OpenGround, "Warrens", vec![]);
            let me = other.join_saved(&saved, [0.0; 3], 0.0).unwrap();
            other.set_loot_seed(721);
            (0..16)
                .map(|_| {
                    let body = ironmaw(&mut other, me);
                    sword(&other, me, body).is_some()
                })
                .collect::<Vec<_>>()
        };
        let rolls = replay();
        assert!(rolls.contains(&true) && rolls.contains(&false));
        assert_eq!(rolls, replay());
    }

    #[test]
    fn companion_loots_its_own_kill_through_the_relay_and_leaves_the_hero_pile() {
        use crate::coop::{host_options, memory_hub, BotGuest, HostSide, Relay};

        let r = rules();
        let world = || Host::new(r, OpenGround, "Warrens", vec![]);
        let mut h = world();
        h.keep_log();
        let hero = h.join("Ava", [0.0; 3], 0.0);
        let relay = Relay::new();
        let mut side = HostSide::open(
            memory_hub(&relay, "Ava"),
            host_options(r, "test", "Veridia", "Ava"),
            &mut h,
        );
        let advance = |h: &mut Host, side: &mut HostSide| {
            side.poll(h, |_, _| ([-2.0, 0.0, -2.5], 0.0));
            h.tick();
            side.publish(h, 0.0).unwrap();
        };
        advance(&mut h, &mut side);
        let save = CharacterSave::from_json(
            include_str!("../../rules/tests/fixtures/character_format1.json"),
            "test",
        )
        .unwrap();
        let mut bot = BotGuest::join(
            memory_hub(&relay, &save.name),
            side.code().unwrap(),
            "test",
            save,
            world(),
        );
        let make = |snap: &crate::host::WorldSnap, me| {
            Host::from_snapshot(r, OpenGround, "Warrens", vec![], None, snap, me)
        };
        for _ in 0..2 {
            advance(&mut h, &mut side);
            bot.side.poll(&mut bot.copy, make);
        }
        let me = bot.side.me().unwrap();
        let body = ironmaw(&mut h, me);
        h.fight.lay_dead(body);
        h.mobs.get_mut(&body).unwrap().dead_since = Some(0.0);
        let (_, pile) = h.corpses().find(|(_, c)| c.owner == me).unwrap();
        assert!(pile
            .things
            .iter()
            .any(|(t, _)| t.gear().is_some_and(|g| g.seeded.is_none())));
        advance(&mut h, &mut side);
        bot.step(0.05, |_, _| 0.0, make);
        assert!(sword(&h, me, body).is_some(), "wait for the host");
        advance(&mut h, &mut side);
        bot.step(0.05, |_, _| 0.0, make);
        assert!(h.log().unwrap().iter().any(|i| i.who == me
            && matches!(
                i.intent, Intent::Loot { corpse, index: None } if corpse == body as u32
            )));
        assert!(h.lootable_near(me).is_none());
        assert!(sword(&h, hero, body).is_some());
        assert_eq!(h.inventory(me), bot.copy.inventory(me));
        assert!(h
            .player(me)
            .unwrap()
            .kit
            .boss_rewards
            .0
            .contains("war_chief_ironmaw"));
    }

    #[test]
    fn ironmaw_full_bag_does_not_spend_a_guarantee_or_steal_another_pile() {
        let r = rules();
        let mut h = Host::new(r, OpenGround, "Warrens", vec![]);
        let me = h.join("Ava", [0.0; 3], 0.0);
        let friend = h.join("Ben", [0.0; 3], 0.0);
        let u = ironmaw(&mut h, me);
        let index = sword(&h, me, u).unwrap();
        let inv = &mut h.players.get_mut(&me).unwrap().inventory;
        let thing = inv
            .worn_at(paperdoll_index(Slot::MainHand))
            .unwrap()
            .thing
            .clone();
        for _ in 0..inv.cells().len() {
            inv.apply(
                r,
                ItemOp::Take {
                    thing: thing.clone(),
                    count: 1,
                },
            )
            .unwrap();
        }
        h.loot(me, u, Some(index));
        assert!(h.player(me).unwrap().kit.boss_rewards.0.is_empty());
        assert_eq!(sword(&h, me, u), Some(index));
        h.item_op(me, ItemOp::Destroy { from: Loc::Pack(0) });
        h.loot(me, u, Some(index));
        assert!(h
            .player(me)
            .unwrap()
            .kit
            .boss_rewards
            .0
            .contains("war_chief_ironmaw"));
        assert!(sword(&h, me, u).is_none());
        assert!(sword(&h, friend, u).is_some());
        h.loot(friend, u, None);
        assert!(h.corpses().any(|(body, c)| body == u && c.owner == me));
        assert!(h.lootable_near(friend).is_none());
    }

    #[test]
    fn a_looted_bag_goes_onto_the_back_and_adds_its_cells() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        let m = h
            .spawn_mob("redjaw_scout", 9, [0.0, 0.0, 6.0], 0.0, 1, 0)
            .unwrap();
        let bag = rules()
            .loot_bag(solvane_rules::data::Rarity::Uncommon, 9)
            .unwrap();
        let cells = bag.slots as usize;
        let drop = solvane_rules::Drop {
            coin: 0,
            trophies: vec![],
            items: vec![],
            runes: vec![],
            bags: vec![bag],
        };
        h.leave_loot(m, me, drop, "gnoll", None);
        let before = h.inventory(me).unwrap().cells().len();
        stand(&mut h, me, [0.0, 0.0, 4.0]);
        h.apply_intent(
            me,
            Intent::Loot {
                corpse: m as u32,
                index: None,
            },
        );
        let inv = h.inventory(me).unwrap();
        assert!(inv.get(Loc::BagSlot(0)).is_some(), "the bag is worn");
        assert_eq!(inv.cells().len(), before + cells);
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
            h.reward_kill(m, my);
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
        // What is carried, a looted bag that went onto the back included.
        let carried = |h: &Host| {
            let inv = h.inventory(me).unwrap();
            let worn_bags = (0..inv.bag_slots() as u8)
                .filter(|b| inv.get(Loc::BagSlot(*b)).is_some())
                .count();
            inv.cells().iter().filter(|(_, s)| s.is_some()).count() + worn_bags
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
        assert!(h.take_events().iter().any(|e| matches!(e.event,
            Event::ItemHandled { who, action: ItemAction::Wear } if who == me)));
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
        assert!(!ev.iter().any(|e| matches!(e, Event::ItemHandled { .. })));
        assert!(ev.iter().any(|e| matches!(e, Event::ItemRefused { .. })));
    }

    #[test]
    fn test_prey_dies_to_a_real_kill_and_leaves_loot() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0.0, 0.0, 0.0], 0.0);
        stand(&mut h, me, [0.0, 0.0, 0.0]);
        // The same attacker must live through twelve rolls. The prey
        // still needs to take a real hit, die and roll its ordinary loot.
        h.apply_intent(me, Intent::Cheat(crate::intent::Cheat::God(true)));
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
        // A snapshot without the original payment must not invent one.
        assert!(matches!(click.corpse(&h, me, bare), Clicked::Said(l) if l.contains("nothing")));
        let mut purse = 0;
        let mut receipt = 0;
        for e in h.take_events() {
            click.on_event(&e, me);
            if let Event::Looted { who, corpse, coin, .. } = e.event {
                assert_eq!(who, me);
                purse += coin;
                if corpse == bare {
                    receipt += coin;
                }
            }
        }
        assert!(receipt > 0);
        let amount = solvane_rules::inventory::coin_text(receipt);
        for _ in 0..2 {
            assert!(matches!(click.corpse(&h, me, bare), Clicked::Said(l) if l.contains(&amount)));
            assert_eq!(h.inventory(me).unwrap().coin(), purse);
        }
        assert_eq!(click.open(), None);
        // From afar the loot stays shut.
        stand(&mut h, me, [40.0, 0.0, 0.0]);
        assert!(matches!(click.corpse(&h, me, full), Clicked::Said(l) if l.contains("far")));
        // In reach it opens, and shuts again when the player walks off.
        stand(&mut h, me, [0.0, 0.0, 0.0]);
        assert_eq!(click.corpse(&h, me, full), Clicked::Opened);
        click.tick(&h, me);
        assert_eq!(click.corpse_open(), Some(full));
        assert!(crate::item_view::loot(&h, me, &crate::loot_click::LootFrom::Corpse(full)).is_some_and(|l| !l.things.is_empty()));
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

#[cfg(test)]
mod forge_rewards {
    use super::*;
    use crate::{dungeon::delves::DelveRules, host::OpenGround};
    use solvane_areas::dungeon::Warren;
    use std::sync::Arc;

    #[test]
    #[ignore = "loads the campaign, installs the forge fixtures and kills three bosses"]
    fn personal_seal_and_shared_sluice_key() {
        let root = crate::game_root().join("../data");
        let w = Arc::new(Warren::load(&root.join("dungeons"), "sunken_forge_of_bel_khaz").unwrap());
        let rules = solvane_rules::test_rules();
        let mut h = Host::new(rules, OpenGround, "Forge", vec![]);
        DelveRules::from_warrens(&[w]).install(&mut h).unwrap();
        let gate = [9837., 100., -55.];
        let me = h.join("Ada", gate, 0.);
        let other = h.join("Fin", gate, 0.);
        let above = h.join("Lin", [9837., 129., -55.], 0.);
        h.interact(other, "khaz_service");
        assert!(!h.mechanism_open("khaz_service"));
        for (creature, level) in [
            ("foreman_rust_spanner", 23),
            ("slag_colossus", 27),
            ("runesmith_thorek", 30),
        ] {
            let ctx = rules.drop_context(creature, level, true).unwrap();
            assert_eq!(ctx.seeded_pool.len(), 1);
            let unit = h
                .spawn_mob(creature, level, gate, 0., usize::MAX, 0)
                .unwrap();
            h.reward_kill(unit, h.player(me).unwrap().unit);
            if level == 23 {
                assert!(h.mechanism_open("khaz_sluice_key"));
                h.interact(other, "khaz_service");
                assert!(h.mechanism_open("khaz_service"));
            }
            for who in [me, other, above] {
                let log = &h.player(who).unwrap().kit.quests;
                assert_eq!(
                    log.seals.contains("seal_of_the_forge"),
                    level == 30 && who != above
                );
            }
        }
        let old: solvane_rules::quests::QuestLog = serde_json::from_str("{}").unwrap();
        assert!(old.seals.is_empty());
    }

    // Over budget: it alone proves that these quests can be finished. Twenty could not.
    #[test]
    fn every_mark_a_quest_looks_for_can_be_read_where_it_stands() {
        let rules = solvane_rules::test_rules();
        let data = solvane_base::repo::data();
        let book = solvane_rules::quests::QuestBook::load(data.join("world/veridia/quests.json"), rules).unwrap();
        let mut h = Host::new(rules, OpenGround, "Marks", vec![]);
        h.set_quests(Arc::new(book));
        let book = h.quests().unwrap().clone();
        let warrens: Vec<_> = Warren::load_all(&data.join("dungeons")).unwrap().into_iter().map(Arc::new).collect();
        let marks: std::collections::BTreeSet<_> =
            warrens.iter().flat_map(|w| w.fixtures().map(|f| f.id.clone())).collect();
        DelveRules::from_warrens(&warrens).install(&mut h).unwrap();
        let mut read = 0;
        for q in &book.file.quests {
            for (i, step) in q.steps.iter().enumerate() {
                let Some(id) = step.fixture.as_ref().filter(|id| marks.contains(*id)) else {
                    assert!(step.fixture.as_ref().is_none_or(|id| id.contains('/')), "{}: no {:?}", q.id, step.fixture);
                    continue;
                };
                let mut at = h.quest_fixture(id).unwrap_or_else(|| panic!("{}: nothing to find for `{id}`", q.id));
                let doors = warrens.iter().flat_map(|w| w.fixtures());
                if let Some(door) = doors.into_iter().find(|f| &f.id == id && matches!(f.kind, solvane_areas::dungeon::FixtureKind::ProgressDoor(_))) {
                    at = flat::ahead(at, door.yaw_deg, 1.4);
                }
                let me = h.join(&format!("Reader {read}"), at, 0.);
                let on = solvane_rules::quests::Active { step: i, ..Default::default() };
                h.players.get_mut(&me).unwrap().kit.quests.active.insert(q.id.clone(), on);
                // A door may take several blows.
                for _ in 0..5 {
                    h.interact(me, id);
                }
                h.quest_places_reached();
                assert_eq!(h.player(me).unwrap().kit.quests.active[&q.id].step, i + 1, "{}: {id}", q.id);
                h.leave(me);
                read += 1;
            }
        }
        assert!(read >= 23, "{read}");
    }

    #[test]
    #[ignore = "operate both independent assay gates and persist the furnace clutch"]
    fn forge_assay_and_return() {
        let root = crate::game_root().join("../data");
        let w = Warren::load(&root.join("dungeons"), "sunken_forge_of_bel_khaz").unwrap();
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Forge", vec![]);
        let rules = DelveRules::from_warrens(&[std::sync::Arc::new(w)]);
        rules.install(&mut h).unwrap();
        let me = h.join("Ash", [9933., 81., 62.], 0.);
        for (id, x, at) in [(0, 9933., [9908., 88., 8.]), (1, 9941., [9900., 81., 68.])] {
            let lock = format!("khaz_lock{id}");
            h.put_player(me, [x, 81., 62.], 0.);
            h.interact(me, &lock);
            assert!(!h.mechanism_open(&lock));
            h.put_player(me, at, 0.);
            h.interact(me, &format!("khaz_feed{id}"));
            h.put_player(me, [x, 81., 62.], 0.);
            h.interact(me, &lock);
            assert!(h.mechanism_open(&lock));
        }
        h.put_player(me, [9728., 97., -13.], 0.);
        h.interact(me, "khaz_furnace_clutch");
        let mut cold = Host::new(solvane_rules::test_rules(), OpenGround, "Forge", vec![]);
        rules.install(&mut cold).unwrap();
        cold.restore_fixtures(h.opened_fixtures());
        for id in ["khaz_lock0", "khaz_lock1", "khaz_furnace_clutch"] {
            assert!(cold.mechanism_open(id));
        }
    }
}
