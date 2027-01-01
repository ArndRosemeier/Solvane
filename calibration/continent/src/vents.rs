//! The vents of the open land (`vents` in a region's file), as the game makes them.
//! `CONT_VENTS=9,11,12.5`: the clock they go by stands at one second for each view of
//! `CONT_SHOTS` in turn (the last holds on); without it none are drawn.
use super::{bad, num, setting};
use engine::prelude::*;
use solvane_areas::{continent::Continent, life::LifeData, Area};
use solvane_game::dungeon::delves::{DelveSet, DelveSetPlan};
use solvane_game::host::Host;
use solvane_game::intent::PlayerId;
use solvane_game::space::LandSpace;
use std::path::Path;
use std::sync::Arc;

pub struct Vents {
    host: Host,
    plan: Option<DelveSetPlan>,
    set: Option<DelveSet>,
    times: Vec<f32>,
}

impl Vents {
    pub fn load(data: &Path, life: &LifeData, area: &Arc<Area>, c: &Arc<Continent>) -> EngineResult<Option<Self>> {
        let Some(list) = setting("CONT_VENTS") else { return Ok(None) };
        let second = |at: &str| at.trim().parse::<f32>().map_err(|_| bad(format!("CONT_VENTS: {at} is not a number of seconds")));
        let times = list.split(',').map(second).collect::<EngineResult<Vec<_>>>()?;
        let mut plan = DelveSetPlan::prepare(&[], &data.join("../game/assets/props"))?;
        plan.add_open_vents(c, life)?;
        let rules: &'static solvane_rules::Rules = Box::leak(Box::new(solvane_rules::Rules::load(data).map_err(bad)?));
        let land = LandSpace { area: area.clone(), continent: Some(c.clone()) };
        let mut host = Host::new(rules, land, "Veridia", vec![]);
        plan.rules().install(&mut host).map_err(bad)?;
        Ok(Some(Self { host, plan: Some(plan), set: None, times }))
    }

    /// Every frame. The clock moves on to the second of this frame's view.
    pub fn show(&mut self, world: &mut World, frame_no: u64, dt: f32) -> EngineResult<()> {
        let view = (frame_no.saturating_sub(1) / num("CONT_HERO_FRAMES", 40.0).max(1.0) as u64) as usize;
        let at = self.times.get(view).or(self.times.last()).copied().unwrap_or(0.0);
        while self.host.time_s() < at {
            self.host.tick();
        }
        if let Some(plan) = self.plan.take() {
            self.set = Some(plan.spawn(world, &self.host, &[])?);
        }
        self.set.as_mut().map_or(Ok(()), |set| set.sync(world, &self.host, PlayerId(0), dt))
    }
}
