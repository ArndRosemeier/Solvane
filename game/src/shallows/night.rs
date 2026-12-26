//! What moves and shines over a night reef (`crate::land::seabed::night`):
//! the light its glowing clumps throw on rock and sand, and the jellies and
//! sparks of plankton (`super::jellies`). The clumps' light and the sparks
//! come with the dark; the jellies are there by day too.
use super::jellies::{Jellies, Stretch};
use crate::land::seabed::night::{clumps_near, lanes_near, Clump};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_base::ease::smoothstep;

/// How bright a clump's lamp is in the dark, how far it reaches and how high
/// over the clump it hangs, m.
const BRIGHT: f32 = 9.;
const REACH_M: f32 = 6.5;
const OVER_M: f32 = 0.85;
/// A clump's lamp is full this near the swimmer and out at the second.
const LIT_M: [f32; 2] = [26., 38.];
/// How much of the glow is left by day.
const BY_DAY: f32 = 0.12;
/// Lanes farther off have no jellies.
const LANES_M: f32 = 95.;

/// What the water round the swimmer holds, made on a worker.
pub(super) struct Plan {
    clumps: Vec<Clump>,
    stretches: Vec<Stretch>,
}

impl Plan {
    pub(super) fn prepare(c: &Continent, focus: Vec3) -> Self {
        // The swimmer moves on before the next plan is made.
        Self { clumps: clumps_near(c, focus, LIT_M[1] + 30.), stretches: lanes_near(c, focus, LANES_M) }
    }
}

#[derive(Default)]
pub(super) struct Night {
    lamps: Vec<(Clump, LampId)>,
    jellies: Jellies,
}

fn lamp(clump: &Clump, strength: f32) -> Lamp {
    Lamp::point(clump.at + Vec3::Y * OVER_M, clump.glow(), BRIGHT * strength, REACH_M).shadows(false)
}

impl Night {
    /// The lamps and jellies of the water round the swimmer.
    pub(super) fn settle(&mut self, world: &mut World, plan: Plan) -> EngineResult<()> {
        for (_, id) in self.lamps.drain(..) {
            world.remove_lamp(id);
        }
        for clump in plan.clumps {
            self.lamps.push((clump, world.add_lamp(lamp(&clump, 0.))?));
        }
        self.jellies.settle(world, plan.stretches)
    }

    pub(super) fn update(&mut self, world: &mut World, focus: Vec3, time: f32) -> EngineResult<()> {
        let dark = world.physical_sky().map_or(0., |s| 1. - crate::ambient::daylight(s.hour));
        world.set_glow_channel(crate::glow::NIGHT_REEF, BY_DAY + (1. - BY_DAY) * dark, None)?;
        for (clump, id) in &self.lamps {
            let near = 1. - smoothstep(LIT_M[0], LIT_M[1], clump.at.distance(focus));
            world.set_lamp(*id, lamp(clump, dark * near))?;
        }
        self.jellies.update(world, focus, time, dark)
    }
}
