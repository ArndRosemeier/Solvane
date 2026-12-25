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
        ItemIcons {
            dir: ui_dir.to_path_buf(),
            looks,
            found: BTreeMap::new(),
        }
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
                    .chain(
                        made.iter()
                            .flatten()
                            .filter_map(|m| m.strip_prefix("ui/").map(str::to_string)),
                    )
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

    #[test]
    fn a_weapon_of_any_tier_shows_its_picture() {
        let ui = solvane_base::repo::game().join("ui");
        let mut icons = ItemIcons::new(&ui, None);
        assert!(icons.of("no_such_thing").is_none());
        for id in ["crossbow", "crossbow_t9"] {
            assert_eq!(icons.of(id).as_deref(), Some("icons/items/crossbow.webp"));
        }
    }
}
