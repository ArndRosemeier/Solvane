//! Where the picture of an item lies, for every page that shows items
//! (the bags, the vendors, a quest's rewards).

use crate::item_view::{base_of_icon, rune_icon, trophy_icon};
use crate::items_look::ItemLooks;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Finds item pictures and remembers them, so a page asks the disk once.
pub struct ItemIcons {
    dir: PathBuf,
    looks: Option<ItemLooks>,
    found: BTreeMap<String, Option<String>>,
}

impl ItemIcons {
    pub fn new(ui_dir: &Path, looks: Option<ItemLooks>) -> Self {
        ItemIcons { dir: ui_dir.to_path_buf(), looks, found: BTreeMap::new() }
    }

    /// The icon of an item base or goods id (`item_view::Card::icon`), relative to the skin
    /// folder.
    pub fn of(&mut self, base: &str) -> Option<String> {
        let (dir, looks) = (&self.dir, &self.looks);
        let of_base = base_of_icon(base);
        self.found
            .entry(base.to_string())
            .or_insert_with(|| {
                let made = [base, of_base].map(|b| looks.as_ref().map(|l| l.item_icon(b)));
                rune_icon(base)
                    .into_iter()
                    .chain(made.iter().flatten().filter_map(|m| m.strip_prefix("ui/").map(str::to_string)))
                    .chain([format!("icons/items/{of_base}.webp")])
                    .chain(trophy_icon(base))
                    .find(|p| dir.join(p).exists())
            })
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::DOOR_KEY;
    use crate::item_view::goods_icon;
    use solvane_rules::inventory::Goods;
    use solvane_rules::quests::QuestBook;

    #[test]
    fn a_weapon_of_any_tier_shows_its_picture() {
        let ui = solvane_base::repo::game().join("ui");
        let mut icons = ItemIcons::new(&ui, None);
        assert!(icons.of("no_such_thing").is_none());
        for id in ["crossbow", "crossbow_t9"] {
            assert_eq!(icons.of(id).as_deref(), Some("icons/items/crossbow.webp"));
        }
    }

    /// A thing with no picture is an empty cell in the bags. New goods that the game makes belong
    /// in this list, and their picture in `tools/icons/items.json`.
    #[test]
    fn all_goods_the_game_makes_have_a_picture() {
        let rules = solvane_rules::test_rules();
        let book = QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), rules).unwrap();
        let mut all: Vec<Goods> = rules.loot.mob_families.keys().map(|family| rules.trophy(family, 7)).collect();
        all.extend(rules.augments.augments.iter().filter(|a| !a.price.is_free()).map(|a| rules.rune(&a.id, 10).unwrap()));
        for class in rules.classes.keys() {
            all.extend(rules.class_spells(class).map(|a| rules.scroll(class, &a.id).unwrap()));
        }
        all.extend(book.all_quests().flat_map(|q| &q.steps).filter_map(|s| s.quest_thing()));
        let thing = |id: &str, kind: &str| Goods { id: id.into(), name: id.into(), kind: kind.into(), value: 1, weight: 0.1 };
        let e = &rules.events;
        all.extend([&e.star.metal, &e.tide.pearls, &e.moons.petals, &e.stag.hoard].map(|r| thing(&r.id, "material")));
        all.push(thing("some_den/cell_key", DOOR_KEY));
        let mut icons = ItemIcons::new(&solvane_base::repo::game().join("ui"), None);
        let bare: Vec<String> = all.iter().filter(|g| icons.of(&goods_icon(rules, g)).is_none()).map(|g| g.id.clone()).collect();
        assert!(bare.is_empty(), "no picture for {bare:?}");
    }
}
