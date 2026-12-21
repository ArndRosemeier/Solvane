//! Inspect the three readings of the dock against the actual dungeon carve.
#[path = "support/temple.rs"]
mod temple;
fn main() -> engine::prelude::EngineResult<()> {
    temple::survey(
        "cinderwick_under_vaults",
        &["shaft", "loft", "keel", "deck"],
        [-1322., -62., 3381.],
        [-1164., 4., 3549.],
        240.,
        0.18,
    )
}
