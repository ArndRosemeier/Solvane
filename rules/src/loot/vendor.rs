//! One piece on a vendor's table (`economy.json` → `trades`, `vendors`),
//! reached only through [`Rules::loot`]. The vendor lays out how many and at
//! which item levels (`Rules::vendor_stock`); this picks the piece.

use super::{pick_craft, pick_good, Item, ItemSpec};
use crate::data::Rarity;
use crate::load::{LoadError, Rules};
use crate::rng::Rng;

/// The region whose bias every Loom-Forged piece takes.
pub(super) const LOOM_FORGED_REGION: &str = "veridia";

impl Rules {
    /// A base of the trade's wares, any equally. A plain ware is Common, made as
    /// `vendors.ware_craft` says (a ring, which is never plain, is Uncommon); a Loom-Forged piece rolls its rarity by the trade's
    /// own odds, or else from `vendors.procedural_rarity` (a plain one is a masterwork),
    /// and takes the Veridian bias.
    pub(super) fn ware_item(
        &self,
        trade: &str,
        ilvl: u32,
        loom_forged: bool,
        seed: u64,
    ) -> Result<Item, LoadError> {
        let t = self.trade(trade)?;
        let bases: Vec<&str> = (self.items.bases.iter())
            .filter(|b| t.wares.contains(&b.kind))
            .map(|b| b.id.as_str())
            .collect();
        if bases.is_empty() {
            return Err(LoadError(format!(
                "trade `{trade}`: no item base of its wares"
            )));
        }
        let mut rng = Rng::new(seed);
        let (rarity, craft) = if loom_forged {
            pick_good(&mut rng, t.rarity.as_ref().unwrap_or(&self.economy.vendors.procedural_rarity))
        } else {
            (Rarity::Common, pick_craft(&mut rng, &self.economy.vendors.ware_craft))
        };
        let base = bases[(rng.next_u64() % bases.len() as u64) as usize];
        let spec = ItemSpec {
            base: base.to_string(),
            rarity: self.plain_on(self.base(base)?, rarity),
            ilvl: ilvl.clamp(1, self.items.ilvl_max),
            region: loom_forged.then(|| LOOM_FORGED_REGION.to_string()),
            lineage: None,
            quality: None,
            crafted: false,
            craft: Some(craft),
            class: None,
        };
        self.build_item(&spec, rng.next_u64())
    }
}
