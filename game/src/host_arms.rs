//! What mobs carry: each mob that may hold a weapon (`loot.json` → `arms`) has
//! a seed of its own, and the rules make the weapon from it
//! ([`LootSource::Carried`]). The body holds it, the kill leaves it, and a
//! guest who is told the seed sees the same one.

use super::*;
use engine::rng::mix64;
use solvane_rules::{Item, LootSource};

impl Host {
    /// Mob `unit` comes into the world with what this turn of its slot has for
    /// it. Walking away and back changes nothing; its death or a new day does.
    pub(super) fn take_up_arms(&mut self, unit: UnitId) {
        let Some(m) = self.mobs.get(&unit) else {
            return;
        };
        let may = !self.rules.arms_of(&m.creature).is_empty();
        let slot = self.veteran_key(unit);
        let turn = self.fallen.get(&slot).copied().unwrap_or(0) ^ (self.trade_day() << 32);
        let seed = mix64(self.loot_seed ^ mix64(slot ^ mix64(turn)));
        if let Some(m) = self.mobs.get_mut(&unit) {
            m.arms = may.then_some(seed);
        }
    }

    /// It fell: whoever comes in its place brings something else.
    pub(super) fn lay_down_arms(&mut self, unit: UnitId) {
        *self.fallen.entry(self.veteran_key(unit)).or_default() += 1;
    }

    /// The weapon mob `unit` holds, if any.
    pub fn carried(&self, unit: UnitId) -> Option<Item> {
        let m = self.mobs.get(&unit)?;
        let from = LootSource::Carried {
            creature: &m.creature,
            level: m.level,
            rank: m.rank,
        };
        match self.rules.loot(&from, m.arms?) {
            Ok(drop) => drop.items.into_iter().next(),
            Err(e) => {
                crate::glog!("solvane: what {} carries: {e}", m.creature);
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encounters::{Camp, CreatureLooks};
    use crate::intent::{Cheat, Intent};
    use solvane_rules::inventory::Thing;

    #[test]
    fn what_a_mob_holds_lies_in_its_loot_and_the_next_brings_its_own() {
        let camp: Camp = serde_json::from_str(
            r#"{ "id": "test", "name": "Test camp", "at": [0.0, 0.0],
                 "site": { "kind": "bivouac", "seed": 5, "shelters": 2, "totem": true },
                 "mobs": [ { "creature": "redjaw_guard", "level": 9, "role": "folk" } ] }"#,
        )
        .unwrap();
        let looks =
            CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Downs", vec![]);
        crate::camps::spawn(&mut h, vec![camp], &looks, |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
        let me = h.join("Ava", [3.0, 0.0, 3.0], 0.0);
        let u = h.mobs().map(|m| m.unit).min().unwrap();
        let mut seeds = std::collections::BTreeSet::new();
        for _ in 0..3 {
            seeds.insert(h.mobs[&u].arms.expect("a guard may carry a weapon"));
            let held = h.carried(u).expect("a guard is never without one");
            // Going away and coming back brings no other.
            h.take_up_arms(u);
            assert_eq!(h.carried(u).as_ref(), Some(&held));
            let hp = h.fight.unit(u).hp();
            let mine = Some(h.player(me).unwrap().unit);
            h.fight.harm_from(
                mine,
                u,
                hp + 1.0,
                solvane_rules::Cause::Status("test".into()),
            );
            h.tick();
            let left = (h.corpses())
                .filter(|(c, _)| *c == u)
                .flat_map(|(_, c)| c.things.iter());
            let same = left
                .filter(|(t, _)| matches!(t, Thing::Gear(i) if **i == held))
                .count();
            assert_eq!(same, 1, "{} is not in the loot", held.name);
            h.apply_intent(me, Intent::Cheat(Cheat::Respawn));
            h.tick();
            h.tick();
        }
        assert_eq!(seeds.len(), 3, "the next one brings something of its own");
    }
}
