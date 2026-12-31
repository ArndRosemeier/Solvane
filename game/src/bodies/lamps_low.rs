//! Lamps burn low round a fire eater (`ai.json` `hangs.fire_eaters`): nearly out where it waits, half
//! where it fights, and one after the other on its way between. When it is dead they burn again.
//! That is how one knows where it is. Each seat works it out from where the body is.
use engine::prelude::*;
use solvane_rules::crew::FireEaters;
use std::collections::BTreeMap;

/// Only what burns and stands: a torch, a lantern, a fire bowl. (A spell's light, a steady glow
/// and what somebody carries stay.)
const BURNS: f32 = 0.3;
/// A lamp goes down or comes back in about so long (s).
const GOES_S: f32 = 0.9;
/// Beyond the reach it falls off over so much of it.
const EDGE: f32 = 0.25;

#[derive(Default)]
pub struct LampsLow {
    /// Of each lamp that does not burn as it should: its own strength and the share it has now.
    low: BTreeMap<LampId, (f32, f32)>,
}

impl LampsLow {
    /// `eaters`: where each living one is, and whether it waits under its roof.
    pub fn update(&mut self, world: &mut World, ai: &FireEaters, eaters: &[(Vec3, bool)], dt: f32) -> EngineResult<()> {
        if eaters.is_empty() && self.low.is_empty() {
            return Ok(());
        }
        let lamps: Vec<(LampId, Vec3, f32)> = world.lamps().filter(|(_, l, _)| l.flicker >= BURNS && l.shadow_ignore.is_none()).map(|(id, l, _)| (id, l.position, l.intensity)).collect();
        // One that has streamed out is another lamp when it comes back.
        self.low.retain(|id, _| lamps.iter().any(|(l, ..)| l == id));
        for (id, at, now) in lamps {
            let to = share(ai, eaters, at);
            let (own, was) = self.low.get(&id).copied().unwrap_or((now, 1.));
            if to >= 1. && was >= 1. {
                continue;
            }
            let share = was + (to - was) * (1. - (-dt / GOES_S * 3.).exp());
            let there = to >= 1. && share > 0.99;
            let mut lamp = world.lamp(id).cloned().ok_or(EngineError::UnknownEntity)?;
            lamp.intensity = if there { own } else { own * share };
            world.set_lamp(id, lamp)?;
            if there {
                self.low.remove(&id);
            } else {
                self.low.insert(id, (own, share));
            }
        }
        Ok(())
    }
}

/// How much of its light a lamp at `at` keeps.
fn share(ai: &FireEaters, eaters: &[(Vec3, bool)], at: Vec3) -> f32 {
    let of = |(eater, waits): &(Vec3, bool)| {
        let least = if *waits { ai.waits } else { ai.fights };
        let past = (eater.distance(at) / ai.lamps_m - 1.) / EDGE;
        least + (1. - least) * past.clamp(0., 1.)
    };
    eaters.iter().map(of).fold(1., f32::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lamps_burn_low_round_it_and_as_before_when_it_has_gone() {
        let ai = &solvane_rules::test_rules().ai.hangs.fire_eaters;
        let mut world = World::new();
        let lamp = |x: f32, flicker: f32| Lamp::point((x, 2., 0.), rgb(255, 180, 90), 4., 9.).flicker(flicker);
        let [near, far, spell] = [(3., 0.4), (60., 0.4), (3., 0.1)].map(|(x, f)| world.add_lamp(lamp(x, f)).unwrap());
        let mut low = LampsLow::default();
        let light = |w: &World, id| w.lamp(id).unwrap().intensity;
        let mut run = |world: &mut World, eaters: &[(Vec3, bool)]| (0..240).for_each(|_| low.update(world, ai, eaters, 1. / 60.).unwrap());
        run(&mut world, &[(Vec3::ZERO, true)]);
        assert!((light(&world, near) - 4. * ai.waits).abs() < 0.05, "{}", light(&world, near));
        assert_eq!((light(&world, far), light(&world, spell)), (4., 4.));
        run(&mut world, &[(Vec3::X * 60., false)]);
        assert_eq!(light(&world, near), 4., "it went on, and the lamp burns as it did");
        assert!((light(&world, far) - 4. * ai.fights).abs() < 0.05);
        run(&mut world, &[]);
        assert_eq!(light(&world, far), 4.);
    }
}
