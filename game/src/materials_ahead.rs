//! The materials first used in the middle of play: the shimmer of a doorway
//! that opens, the glass and falls of a town that comes near. Checking a
//! material's shader code takes several milliseconds, too long for a frame,
//! and Engine checks each piece of code once a run. So a loading thread
//! checks them here, and `World::add_material` then takes next to no time.
//!
//! A material that play makes later than the loading screen belongs in this
//! list.
use engine::error::EngineResult;
use engine_waterfalls::WaterfallMaterial;

/// Checks every one of them, on the thread that calls it.
pub fn check() -> EngineResult<()> {
    WaterfallMaterial::check_ahead()?;
    for material in [
        crate::portals::way_through(),
        crate::towns::canopy::ascension(),
        engine_canopy::glass(),
        crate::pockets::star_glass(),
        crate::dungeon::reverse_current(),
        crate::dungeon::burning(),
        crate::dungeon::drowned_conclave(),
        crate::dungeon::beating_briar(),
    ]
    .into_iter()
    .chain(crate::rifts::materials())
    {
        material.check()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "slow: compiles fourteen shaders"]
    fn every_material_of_play_is_right() {
        super::check().unwrap();
    }
}
