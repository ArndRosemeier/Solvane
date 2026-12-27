//! Personal drops share the corpse loot lifetime. Only the host chooses a
//! position, a deadline or the stack restored on pickup.
use super::{CORPSE_LOOT_S, Event, Host, LOOT_RANGE_M, PlayerId, Refused, interaction_distance};
use serde::{Deserialize, Serialize};
use solvane_rules::inventory::{ItemId, ItemOp, Loc, Stack, Thing};

/// Mutate only via Host::drop_item, Host::pick_up and Host::expire_drops.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Drops(Vec<Drop>);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Drop {
    stack: Stack,
    feet: [f32; 3],
    until: f32,
}

impl Drop {
    fn reachable(&self, feet: [f32; 3], now: f32) -> bool {
        self.until > now && interaction_distance(feet, self.feet) <= LOOT_RANGE_M
    }
}

impl Host {
    /// Only loose items in the satchel and openable bags. Quest-only goods
    /// include unique keys. Ordinary trophies may still have a quest marker.
    pub(crate) fn drop_candidate(&self, who: PlayerId, from: Loc) -> Option<&Stack> {
        if !matches!(from, Loc::Pack(_) | Loc::Bag { .. }) {
            return None;
        }
        let stack = self.inventory(who)?.get(from)?;
        (!matches!(&stack.thing, Thing::Goods(g) if g.kind == solvane_rules::quests::QUEST_KIND))
            .then_some(stack)
    }

    pub(super) fn drop_item(&mut self, who: PlayerId, from: Loc, id: ItemId, count: u32) {
        let Some(stack) = self
            .drop_candidate(who, from)
            .filter(|s| s.id == id && s.count == count)
            .cloned()
        else {
            return self.emit(Event::Refused {
                who,
                why: Refused::CantNow,
            });
        };
        let until = self.time_s() + CORPSE_LOOT_S;
        let p = self.players.get_mut(&who).expect("checked above");
        if !self.fight.unit(p.unit).alive() {
            return self.emit(Event::Refused {
                who,
                why: Refused::CantNow,
            });
        }
        if let Err(why) = p.inventory.apply(self.rules, ItemOp::Destroy { from }) {
            return self.emit(Event::ItemRefused { who, why });
        }
        p.kit.ground.0.push(Drop {
            stack,
            feet: p.feet,
            until,
        });
        self.quest_items(who);
    }

    pub(super) fn expire_drops(&mut self, now: f32) {
        for p in self.players.values_mut() {
            p.kit.ground.0.retain(|d| d.until > now);
        }
    }

    /// Stack and position for glints. The window and the transfer agree on reach.
    pub(crate) fn ground_loot(
        &self,
        who: PlayerId,
        nearby: bool,
    ) -> impl Iterator<Item = (&Stack, [f32; 3])> {
        let now = self.time_s();
        self.player(who).into_iter().flat_map(move |p| {
            p.kit
                .ground
                .0
                .iter()
                .filter(move |d| {
                    if nearby {
                        d.reachable(p.feet, now)
                    } else {
                        d.until > now
                    }
                })
                .map(|d| (&d.stack, d.feet))
        })
    }

    pub(super) fn pick_up(&mut self, who: PlayerId, id: Option<ItemId>) {
        let now = self.time_s();
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        if !self.fight.unit(p.unit).alive() {
            return self.emit(Event::Refused {
                who,
                why: Refused::CantNow,
            });
        }
        let (mut taken, mut refusal) = (false, None);
        let mut why = Refused::NothingToLoot;
        p.kit.ground.0.retain(|d| {
            if id.is_some_and(|id| id != d.stack.id) || d.until <= now {
                return true;
            }
            if !d.reachable(p.feet, now) {
                why = Refused::TooFar;
                return true;
            }
            match p
                .inventory
                .apply(self.rules, ItemOp::Recover(d.stack.clone()))
            {
                Ok(_) => {
                    taken = true;
                    false
                }
                Err(e) => {
                    refusal = Some(e);
                    true
                }
            }
        });
        if taken {
            self.quest_items(who);
        }
        if let Some(why) = refusal {
            self.emit(Event::ItemRefused { who, why });
        } else if !taken {
            self.emit(Event::Refused { who, why });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{OpenGround, Publisher, TICK_HZ};
    use crate::intent::Intent;
    use crate::loot_click::{LootClick, LootFrom};
    use solvane_rules::{
        inventory::{BagDef, paperdoll_index},
        items::Slot,
        test_rules as rules,
    };

    fn drop(from: Loc, s: &Stack) -> Intent {
        Intent::DropItem {
            from,
            id: s.id,
            count: s.count,
        }
    }

    #[test]
    fn a_drop_keeps_wear_and_only_the_host_can_restore_it_once() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0.; 3], 0.);
        let slot = paperdoll_index(Slot::MainHand);
        assert!(h.drop_candidate(me, Loc::Worn(slot)).is_none());
        h.apply_intent(me, Intent::Item(ItemOp::Unequip { slot }));
        let from = Loc::Pack(0);
        let inv = &mut h.players.get_mut(&me).unwrap().inventory;
        inv.set_durability(from, 7.);
        let s = inv.get(from).unwrap().clone();
        h.apply_intent(me, drop(from, &s));
        assert!(h.inventory(me).unwrap().get(from).is_none());
        h.apply_intent(me, Intent::Item(ItemOp::Recover(s.clone())));
        assert!(
            h.inventory(me).unwrap().get(from).is_none(),
            "forged recovery"
        );
        let inv = &mut h.players.get_mut(&me).unwrap().inventory;
        for _ in 0..inv.cells().len() {
            inv.apply(
                rules(),
                ItemOp::Take {
                    thing: s.thing.clone(),
                    count: 1,
                },
            )
            .unwrap();
        }
        h.apply_intent(me, drop(from, &s));
        assert_eq!(h.ground_loot(me, true).count(), 1, "stale slot");
        h.apply_intent(me, LootFrom::Ground.take(None));
        assert_eq!(h.ground_loot(me, true).next().unwrap().0, &s, "full bags");
        h.apply_intent(me, Intent::Item(ItemOp::Destroy { from }));
        let mut clicks = LootClick::default();
        clicks.ground(&h, me);
        let view = crate::item_view::loot(&h, me, clicks.open().unwrap()).unwrap();
        assert_eq!(view.places, [s.id.0]);
        h.apply_intent(me, view.from.take(Some(view.places[0])));
        clicks.tick(&h, me);
        assert!(clicks.open().is_none());
        assert_eq!(h.inventory(me).unwrap().get(from), Some(&s));
        assert_eq!(h.ground_loot(me, false).count(), 0);
        h.apply_intent(me, Intent::Item(ItemOp::Destroy { from }));
        h.apply_intent(me, LootFrom::Ground.take(Some(s.id.0)));
        assert!(h.inventory(me).unwrap().get(from).is_none());
    }

    #[test]
    fn only_the_owner_can_reach_a_drop_before_its_deadline() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0.; 3], 0.);
        let other = h.join("Bram", [0.; 3], 0.);
        let from = Loc::Pack(0);
        let inv = &mut h.players.get_mut(&me).unwrap().inventory;
        inv.apply(
            rules(),
            ItemOp::Take {
                thing: Thing::Goods(rules().trophy("gnoll", 3)),
                count: 3,
            },
        )
        .unwrap();
        let s = inv.get(from).unwrap().clone();
        h.apply_intent(me, drop(from, &s));
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.);
        let mut guest =
            Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, me).unwrap();
        assert_eq!(guest.ground_loot(me, true).next().unwrap().0, &s);
        assert_eq!(guest.ground_loot(other, false).count(), 0);
        h.apply_intent(other, LootFrom::Ground.take(Some(s.id.0)));
        assert!(h.inventory(other).unwrap().get(from).is_none());
        for feet in [[LOOT_RANGE_M + 0.1, 0., 0.], [0., 10., 0.]] {
            h.players.get_mut(&me).unwrap().feet = feet;
            assert_eq!(h.ground_loot(me, true).count(), 0);
            h.apply_intent(me, LootFrom::Ground.take(None));
        }
        h.players.get_mut(&me).unwrap().feet = [0.; 3];
        h.tick = (CORPSE_LOOT_S * TICK_HZ) as u64 - 1;
        assert_eq!(h.ground_loot(me, true).count(), 1);
        h.tick();
        h.apply_intent(me, LootFrom::Ground.take(None));
        assert!(h.inventory(me).unwrap().get(from).is_none());
        assert!(h.player(me).unwrap().kit.ground.0.is_empty());
        guest.apply_tick(&publisher.tick(&h, &[], 0.), me).unwrap();
        assert!(guest.player(me).unwrap().kit.ground.0.is_empty());
    }

    #[test]
    fn loose_stacks_in_bags_can_be_dropped_but_quest_keys_stay_put() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0.; 3], 0.);
        let inv = &mut h.players.get_mut(&me).unwrap().inventory;
        let thing = Thing::Bag(BagDef {
            name: "Bag".into(),
            slots: 8,
            rarity: None,
            value: 50,
            weight: 1.,
        });
        let id = inv
            .apply(rules(), ItemOp::Take { thing, count: 1 })
            .unwrap()
            .added
            .unwrap();
        let bag = inv.wear_bag(rules(), id).unwrap();
        let from = Loc::Bag { bag, cell: 0 };
        let mut g = rules().trophy("gnoll", 3);
        inv.apply(
            rules(),
            ItemOp::Take {
                thing: Thing::Goods(g.clone()),
                count: 3,
            },
        )
        .unwrap();
        inv.apply(
            rules(),
            ItemOp::Move {
                from: Loc::Pack(0),
                to: from,
            },
        )
        .unwrap();
        let s = inv.get(from).unwrap().clone();
        g.kind = solvane_rules::quests::QUEST_KIND.into();
        g.id = "key".into();
        inv.apply(
            rules(),
            ItemOp::Take {
                thing: Thing::Goods(g),
                count: 1,
            },
        )
        .unwrap();
        let key = inv.get(Loc::Pack(0)).unwrap().clone();
        h.apply_intent(me, drop(Loc::Pack(0), &key));
        h.apply_intent(
            me,
            Intent::DropItem {
                from,
                id: s.id,
                count: 1,
            },
        );
        assert_eq!(h.ground_loot(me, true).count(), 0);
        h.apply_intent(me, drop(from, &s));
        assert_eq!(h.ground_loot(me, true).next().unwrap().0, &s);
        assert!(h.inventory(me).unwrap().get(from).is_none());
        h.apply_intent(me, LootFrom::Ground.take(None));
        assert_eq!(h.inventory(me).unwrap().get(Loc::Pack(0)), Some(&key));
        assert_eq!(h.inventory(me).unwrap().get(Loc::Pack(1)), Some(&s));
    }
}
