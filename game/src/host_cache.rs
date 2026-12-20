//! Equipment and scripted finds share the existing world fixture latch.
//! The host prepares contents once, before accepting any interaction.
use super::{Action, Host, Mechanism, Mechanisms, Pos};
use crate::host::{items::take_loot, named::camp_seed, spawner::camp_cell};
use engine::glam::Vec3;
use solvane_rules::{
    inventory::{Inventory, Refusal, Thing},
    Rules,
};
use std::collections::BTreeMap;

/// Authored relics (including the drained vault) keep their original reward.
/// Quest/key fixtures have a different contract and give only their script item.
pub(super) fn prepare_rewards(
    host: &Host,
    m: &mut Mechanism,
    site_level: Option<u32>,
) -> Result<(), String> {
    let Action::Cache { rewards, .. } = &mut m.action else {
        return Ok(());
    };
    if matches!(rewards.as_slice(), [Thing::Goods(g)] if g.kind == "relic") {
        let (level, id) = host.world_map.as_ref().map_or((1, ""), |map| {
            let region = map.region_at([m.at[0], m.at[2]]);
            (region.levels[0].max(1), map.region_continent(region))
        });
        let gear = host
            .rules
            .loot(
                &solvane_rules::LootSource::Treasure {
                    level: site_level.unwrap_or(level),
                    region: id,
                },
                camp_seed(&m.id),
            )
            .and_then(|d| d.one())
            .map_err(|e| format!("treasure {}: {e}", m.id))?;
        rewards.push(Thing::Gear(Box::new(gear)));
    }
    Ok(())
}

/// A full pack must leave the entire cache available. Stage the operations
/// on a copy so a refused second item cannot duplicate the first one.
pub(super) fn claim(
    rules: &Rules,
    inventory: &mut Inventory,
    rewards: &[Thing],
) -> Result<String, Refusal> {
    let mut next = inventory.clone();
    for item in rewards {
        take_loot(rules, &mut next, item.clone(), 1)?;
    }
    *inventory = next;
    Ok(rewards
        .iter()
        .map(Thing::name)
        .collect::<Vec<_>>()
        .join(", "))
}

/// Index permanent handles once, including wild chests. Both the prompt
/// and equipment's proximity signal need only inspect neighbouring cells.
#[derive(Default)]
pub(super) struct HandleIndex {
    cells: BTreeMap<(i32, i32), Vec<String>>,
    // The lever and the barred return it operates may be far apart.
    leaves: Vec<String>,
}

impl HandleIndex {
    pub(super) fn insert(&mut self, m: &Mechanism) {
        if m.leaf().is_some() {
            self.leaves.push(m.id.clone());
        }
        self.cells
            .entry(camp_cell(m.at[0], m.at[2]))
            .or_default()
            .push(m.id.clone());
    }
}

impl Mechanisms {
    pub(super) fn leaves(&self) -> impl Iterator<Item = &Mechanism> {
        self.handles.leaves.iter().map(|id| &self.by_id[id])
    }

    pub(super) fn near(&self, [x, _, z]: Pos, radius: f32) -> impl Iterator<Item = &Mechanism> {
        let (left, top) = camp_cell(x - radius, z - radius);
        let (right, bottom) = camp_cell(x + radius, z + radius);
        self.handles
            .cells
            .range((left, top)..=(right, bottom))
            .filter(move |((_, z), _)| (top..=bottom).contains(z))
            .flat_map(|(_, ids)| ids)
            .map(|id| &self.by_id[id])
    }
}

impl Host {
    /// Nearest unclaimed enchanted cache in 3D, even behind cover. No
    /// location or contents are exposed, only the distance for a visual cue.
    pub fn treasure_distance(&self, feet: Pos, radius: f32) -> Option<f32> {
        if !radius.is_finite() || radius <= 0. || !Vec3::from(feet).is_finite() {
            return None;
        }
        self.mechanisms
            .near(feet, radius)
            .filter(|m| {
                matches!(&m.action, Action::Cache { rewards, after_drain, .. }
                if (!*after_drain || self.sluice().revealed())
                    && rewards.iter().any(|r| r.gear().is_some()))
            })
            .filter(|m| !self.mechanism_open(&m.id))
            .map(|m| Vec3::from(feet).distance_squared(Vec3::from(m.at)))
            .filter(|&d| d <= radius * radius)
            .min_by(f32::total_cmp)
            .map(f32::sqrt)
    }
}
