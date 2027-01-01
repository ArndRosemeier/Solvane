//! Every way an item comes into the world, and the one function that makes
//! loot ([`Rules::loot`]). Each source decides the rarity, item level and base
//! by its own rules (its file in this folder); every item's numbers then come
//! from the one assembler (`Rules::build_item`, private to this module).
//! Nothing outside `rules/src/loot/` can build an item: a new way to find
//! gear is a new `LootSource` variant here, never a roll of its own elsewhere.
//!
//! The rules of every source are shown on one page for Arnd:
//! `cargo run -p solvane_sim --bin loot-rules` writes them from this code and
//! the data (systems/LOOT.md, "Tools").

use super::{Drop, DropContext, Item, ItemSpec};
use crate::data::{Rank, Rarity};
use crate::inventory::Inventory;
use crate::load::{LoadError, Rules};
use crate::quests::QuestDef;

/// Where loot comes from. Same source and seed, same loot.
#[derive(Debug, Clone, Copy)]
pub enum LootSource<'a> {
    /// A kill, rolled for one looter: coin, trophies, items, augment runes and
    /// bags; a veteran's keepsake; a boss's named reward.
    Kill(&'a DropContext),
    /// The weapon a mob comes into the world with, or none: seen in its hand,
    /// and given to its kill ([`DropContext::carried`]). `seed` is the mob's own.
    Carried {
        creature: &'a str,
        level: u32,
        rank: Rank,
    },
    /// A discovery chest: one good item at the site's level, with the region's bias;
    /// a `great` one, at a dungeon's end, is always enchanted.
    Treasure { level: u32, region: &'a str, great: bool },
    /// One piece on a vendor's table: a base of the trade's wares, Common, or
    /// a Loom-Forged piece in a capital.
    Ware {
        trade: &'a str,
        ilvl: u32,
        loom_forged: bool,
    },
    /// A quest's equipment choice for a class. The quest and class make the
    /// seed (the same offer on every preview and reconnect): `seed` is unused.
    Quest { class: &'a str, quest: &'a QuestDef },
    /// The first-return prize: one plain upgrade over what is worn, or none.
    FirstReturn(&'a Inventory),
    /// A new character's plain weapon, and a ranger's blade beside its bow.
    NewCharacter { class: &'a str },
    /// A weapon of the holder's style made by Conjure Armaments.
    Conjured {
        class: &'a str,
        ilvl: u32,
        rarity: Rarity,
    },
    /// A full kit for a class, in paperdoll order (test characters, the
    /// gear-model pin).
    Kit {
        class: &'a str,
        ilvl: u32,
        rarity: Rarity,
    },
    /// One named (seeded) item: a cheat, the Library, the tools.
    Seeded { id: &'a str },
    /// Exactly this item: tests and the tools only, never the game.
    Exact(&'a ItemSpec),
}

impl Drop {
    /// Only items, no coin or trophies.
    pub fn of(items: Vec<Item>) -> Self {
        Drop {
            coin: 0,
            trophies: vec![],
            items,
            runes: vec![],
            bags: vec![],
        }
    }

    /// The one item a source made (a chest, a ware, a conjured weapon).
    pub fn one(self) -> Result<Item, LoadError> {
        let n = self.items.len();
        let mut items = self.items.into_iter();
        match (items.next(), n) {
            (Some(item), 1) => Ok(item),
            _ => Err(LoadError(format!("expected one item, the loot has {n}"))),
        }
    }
}

impl Rules {
    /// The one function that makes loot: every item in the game comes from here.
    pub fn loot(&self, source: &LootSource, seed: u64) -> Result<Drop, LoadError> {
        let one = |item: Result<Item, LoadError>| item.map(|i| Drop::of(vec![i]));
        match *source {
            LootSource::Kill(ctx) => self.kill_drop(ctx, seed),
            LootSource::Carried {
                creature,
                level,
                rank,
            } => self
                .carried_weapon(creature, level, rank, seed)
                .map(|i| Drop::of(i.into_iter().collect())),
            LootSource::Treasure { level, region, great } => one(self.treasure_gear(level, seed, region, great)),
            LootSource::Ware {
                trade,
                ilvl,
                loom_forged,
            } => one(self.ware_item(trade, ilvl, loom_forged, seed)),
            LootSource::Quest { class, quest } => self.quest_gear(class, quest).map(Drop::of),
            LootSource::FirstReturn(inventory) => self
                .first_upgrade(inventory, seed)
                .map(|i| Drop::of(i.into_iter().collect())),
            LootSource::NewCharacter { class } => self.new_character_kit(class, seed).map(Drop::of),
            LootSource::Conjured {
                class,
                ilvl,
                rarity,
            } => one(self.conjured_weapon(class, ilvl, rarity, seed)),
            LootSource::Kit {
                class,
                ilvl,
                rarity,
            } => self.roll_kit(class, ilvl, rarity, seed).map(Drop::of),
            LootSource::Seeded { id } => one(self.roll_seeded(id, seed)),
            LootSource::Exact(spec) => one(self.build_item(spec, seed)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The overview page's section for each source (`loot_digest`). The match is
    /// exhaustive: a new source does not build until it has its section.
    fn page_section(source: &LootSource) -> Option<&'static str> {
        Some(match source {
            LootSource::Kill(_) => "kill",
            LootSource::Carried { .. } => "carried",
            LootSource::Treasure { .. } => "treasure",
            LootSource::Ware { .. } => "vendor",
            LootSource::Quest { .. } => "quest",
            LootSource::FirstReturn(_) => "first_return",
            LootSource::NewCharacter { .. } => "new_character",
            LootSource::Conjured { .. } => "conjured",
            LootSource::Kit { .. } => "kit",
            LootSource::Seeded { .. } => "seeded",
            LootSource::Exact(_) => return None,
        })
    }

    #[test]
    fn every_source_makes_its_loot_and_has_a_section_on_the_rules_page() {
        let r = crate::test_rules();
        let ctx = DropContext::new(12, Rank::Boss, "humanoid");
        let inv = Inventory::new_character(
            &r,
            crate::inventory::Owner {
                class: "wizard".into(),
                level: 1,
            },
            0,
            3,
        )
        .unwrap();
        let (class, ilvl, rarity) = ("wizard", 12, Rarity::Rare);
        let sources = [
            LootSource::Kill(&ctx),
            LootSource::Treasure {
                level: 12,
                region: "veridia",
                great: false,
            },
            LootSource::Ware {
                trade: "smith",
                ilvl,
                loom_forged: true,
            },
            LootSource::FirstReturn(&inv),
            LootSource::NewCharacter { class },
            LootSource::Conjured {
                class,
                ilvl,
                rarity,
            },
            LootSource::Kit {
                class,
                ilvl,
                rarity,
            },
            LootSource::Seeded {
                id: &r.loot.seeded_items[0].id,
            },
        ];
        let page: Vec<&str> = (r.digest_sources().unwrap().iter()).map(|s| s.id).collect();
        for s in &sources {
            let a = r.loot(s, 7).unwrap();
            assert_eq!(
                a,
                r.loot(s, 7).unwrap(),
                "same source and seed, same loot: {s:?}"
            );
            assert!(!a.items.is_empty(), "{s:?} made nothing");
            assert!(
                page.contains(&page_section(s).unwrap()),
                "{s:?} has no section"
            );
        }
        assert!(page.contains(&"quest"));
        assert!(r
            .loot(
                &LootSource::Treasure {
                    level: 3,
                    region: "veridia",
                    great: false,
                },
                1
            )
            .unwrap()
            .one()
            .is_ok());
        assert!(
            r.loot(&sources[6], 1).unwrap().one().is_err(),
            "a kit is more than one item"
        );
    }
}
