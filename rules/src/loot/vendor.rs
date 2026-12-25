//! One piece on a vendor's table (`economy.json` → `trades`, `vendors`),
//! reached only through [`Rules::loot`]. The vendor lays out how many and at
//! which item levels (`Rules::vendor_stock`); this picks the piece.

use super::{pick, Item, ItemSpec};
use crate::data::Rarity;
use crate::load::{LoadError, Rules};
use crate::rng::Rng;

/// The region whose bias every Loom-Forged piece takes.
pub(super) const LOOM_FORGED_REGION: &str = "veridia";

impl Rules {
    /// A base of the trade's wares, any equally. A plain ware is Common; a
    /// Loom-Forged piece rolls its rarity by the trade's own odds, or else from
    /// `vendors.procedural_rarity`, and takes the Veridian bias.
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
        let rarity = if loom_forged {
            let odds = t
                .rarity
                .as_ref()
                .unwrap_or(&self.economy.vendors.procedural_rarity);
            let odds: Vec<(Rarity, f32)> = (odds.iter()).map(|(r, w)| (*r, *w)).collect();
            odds[pick(&mut rng, &odds).unwrap_or(0)].0
        } else {
            Rarity::Common
        };
        let base = bases[(rng.next_u64() % bases.len() as u64) as usize];
        let spec = ItemSpec {
            base: base.to_string(),
            rarity,
            ilvl: ilvl.clamp(1, self.items.ilvl_max),
            region: loom_forged.then(|| LOOM_FORGED_REGION.to_string()),
            lineage: None,
            quality: None,
            crafted: false,
            class: None,
        };
        self.build_item(&spec, rng.next_u64())
    }
}
