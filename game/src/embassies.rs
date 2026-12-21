//! The public consulates and their reciprocal thresholds.
pub use solvane_areas::embassies::{stations, Station, CITIES, HUB};

use crate::townsfolk::FolkSpec;
use solvane_rules::Rules;

/// The watch can be asleep or its town still unbuilt. Resolve its allegiance
/// from the same guard creature that the town will post when it loads.
pub fn watch_faction<'a>(rules: &'a Rules, spec: &FolkSpec, town: &str) -> Option<&'a str> {
    let watch = spec.watch.get(town)?;
    rules.creature(&watch.creature).ok()?.faction.as_deref()
}
