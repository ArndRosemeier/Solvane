//! A veteran's keepsake (`veterans.json` → `keepsake`): one item of its name
//! style's bases, named for it, rolled with its kill ([`Rules::loot`]).

use super::{Item, ItemSpec};
use crate::load::{LoadError, Rules};
use crate::rng::Rng;
use crate::veterans::possessive;
use solvane_base::words::capital;

impl Rules {
    /// The keepsake a veteran of `family` called `owner` leaves for a
    /// looter of `class` (one it can use, where its style has one).
    pub(super) fn veteran_keepsake(
        &self,
        family: &str,
        owner: &str,
        level: u32,
        class: Option<&str>,
        seed: u64,
    ) -> Result<Item, LoadError> {
        let (style, _) = self.veteran_style(family)?;
        let k = &self.veterans.keepsake;
        let mut rng = Rng::new(seed);
        let any = style.bases.iter().any(|b| b == "*");
        let bases: Vec<&crate::items::BaseDef> = self
            .items
            .bases
            .iter()
            .filter(|b| {
                if any {
                    b.slot != crate::items::Slot::MountTack
                } else {
                    style.bases.contains(&b.id)
                }
            })
            .collect();
        let usable: Vec<&crate::items::BaseDef> = match class {
            Some(c) => bases
                .iter()
                .copied()
                .filter(|b| self.can_use(c, b).unwrap_or(false))
                .collect(),
            None => vec![],
        };
        let from = if usable.is_empty() { &bases } else { &usable };
        let base = from[(rng.next_u64() % from.len() as u64) as usize];
        let total: f32 = k.rarity.values().sum();
        let mut x = rng.f32() * total;
        let mut rarity = *k.rarity.keys().last().expect("validated: not empty");
        for (r, w) in &k.rarity {
            if x < *w {
                rarity = *r;
                break;
            }
            x -= w;
        }
        let spec = ItemSpec {
            base: base.id.clone(),
            rarity,
            ilvl: level.max(1),
            region: None,
            lineage: None,
            quality: None,
            crafted: false,
            class: class.map(str::to_string),
        };
        let mut item = self.build_item(&spec, rng.next_u64())?;
        item.name = capital(
            &k.name
                .replace("{owner}'s", &possessive(owner))
                .replace("{owner}", owner)
                .replace("{base}", &base.name),
        );
        Ok(item)
    }
}
