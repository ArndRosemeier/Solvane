//! One world event by itself, as the game draws it, on a quick mesh of the
//! real land: `SCENE=star|tide|herd|moon|stag|whales|ship|volcano`. What each can be asked is at the
//! head of its file.
//!
//! Shoot: `calibration/world_events/README.md`.
mod herd;
mod moon;
mod ship;
mod stag;
mod stage;
mod star;
mod tide;
mod volcano;
mod whales;

fn main() -> engine::prelude::EngineResult<()> {
    match stage::setting("SCENE").as_deref() {
        Some("star") => star::run(),
        Some("tide") => tide::run(),
        Some("herd") => herd::run(),
        Some("moon") => moon::run(),
        Some("stag") => stag::run(),
        Some("whales") => whales::run(),
        Some("ship") => ship::run(),
        Some("volcano") => volcano::run(),
        other => Err(stage::bad(format!(
            "SCENE={}: use star, tide, herd, moon, stag, whales, ship or volcano",
            other.unwrap_or_default()
        ))),
    }
}
