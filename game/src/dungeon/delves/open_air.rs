//! The vents under the open sky (`vents` in a region's file, `areas/src/vents.rs`):
//! the same rules and looks as a dungeon's, on the land.
use super::{cut_stone, steam, DelveSetPlan, SiteRules, Vent};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::life::LifeData;

impl DelveSetPlan {
    /// Every region's vents, for the host and for the eye. Each is a site of its own, so
    /// only those near a player are worked out.
    pub fn add_open_vents(&mut self, c: &Continent, life: &LifeData) -> EngineResult<()> {
        let stone = cut_stone()?;
        let floor = |x: f32, z: f32| Some(c.height(x, z));
        for (region, r) in &life.regions {
            for v in &r.vents {
                let zone = v.zone(region, c).ok_or_else(|| {
                    EngineError::InvalidValue(format!("region {region}: vent {} does not fit its kind", v.id))
                })?;
                self.rules.sites.push(SiteRules::new(&zone.site, 1, vec![], &[], std::slice::from_ref(&zone)));
                let vent = Vent::on(&floor, &zone, steam::Mouth::Sinter, &stone, rgb(130, 123, 118))?;
                self.solids.extend(vent.body());
                self.hazards.push(vent);
            }
        }
        Ok(())
    }
}
