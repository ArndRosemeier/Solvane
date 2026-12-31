//! What one sees of a place's dark hour (docs/dungeons/dark_hours.md): its lamps falter, take the
//! colour of the hour one after the other and burn as they did when it is over. Its faint light and
//! its mist turn with them. Lamps in a spared room, a spell's light and what somebody carries stay.
use engine::lamps::UnderLandLight;
use engine::prelude::*;
use solvane_areas::dungeon::{HazardPhase, Warren};
use std::collections::BTreeMap;

/// Only what burns and stands turns (compare `bodies/lamps_low.rs`).
const BURNS: f32 = 0.1;
/// Each lamp takes about so long (s).
const TURNS_S: f32 = 0.8;
/// Red lamps burn this much brighter: the same light in one colour looks darker.
const BRIGHTER: f32 = 1.35;
/// A torch hangs in its wall: one asks for the room this far round it (m).
const ROUND_M: f32 = 0.9;

#[derive(Default)]
pub struct DarkLight {
    /// Of each lamp that is not as it was: its own colour and strength, and how far it has turned.
    turned: BTreeMap<LampId, (Color, f32, f32)>,
    /// Lamps that were asked already: whether the hour comes to them.
    asked: BTreeMap<LampId, bool>,
    /// How far the air round the camera has turned.
    air: f32,
}

/// How far the light has turned at this moment of the hour (0 to 1), for a lamp whose turn comes
/// `late` (0 to 1).
fn share(phase: HazardPhase, late: f32, time: f32) -> f32 {
    match phase {
        HazardPhase::Dormant => 0.,
        // It falters first: a flutter that grows.
        HazardPhase::Warning(p) => (p - late * 0.3).max(0.) * (0.35 + 0.3 * (time * (9. + 4. * late) + late * 40.).sin()),
        HazardPhase::Active(_) => 1.,
    }
}

impl DarkLight {
    /// Once a frame. `at`: the place the camera is in, if any, and the feet of whoever looks.
    pub fn update(&mut self, world: &mut World, at: Option<(&Warren, Vec3)>, host_time_s: f32, dt: f32) -> EngineResult<()> {
        let dark = at.and_then(|(w, feet)| Some((w, feet, w.dark_hour()?)));
        let phase = dark.map_or(HazardPhase::Dormant, |(_, _, d)| d.phase(host_time_s));
        let ease = 1. - (-dt / TURNS_S * 3.).exp();
        let here = dark.is_some_and(|(w, feet, _)| w.dark_at(feet.to_array()));
        self.air += (if here { share(phase, 0., host_time_s) } else { 0. } - self.air) * ease;
        if phase == HazardPhase::Dormant && self.turned.is_empty() {
            self.asked.clear();
            return Ok(());
        }
        let red = dark.map_or(Color::WHITE, |(_, _, d)| rgb(d.color[0], d.color[1], d.color[2]));
        let lamps: Vec<(LampId, Vec3)> = world.lamps().filter(|(_, l, _)| l.flicker >= BURNS && l.shadow_ignore.is_none()).map(|(id, l, _)| (id, l.position)).collect();
        // One that has streamed out is another lamp when it comes back.
        self.turned.retain(|id, _| lamps.iter().any(|(l, _)| l == id));
        for (id, at) in lamps {
            let comes = *self.asked.entry(id).or_insert_with(|| dark.is_some_and(|(w, ..)| reaches(w, at)));
            let late = (at.x * 12.9898 + at.z * 78.233).sin().abs();
            let to = if comes { share(phase, late, host_time_s) } else { 0. };
            let mut lamp = world.lamp(id).cloned().ok_or(EngineError::UnknownEntity)?;
            let (own, strong, was) = self.turned.get(&id).copied().unwrap_or((lamp.color, lamp.intensity, 0.));
            if to <= 0. && was <= 0. {
                continue;
            }
            let now = was + (to - was) * ease;
            let back = to <= 0. && now < 0.01;
            (lamp.color, lamp.intensity) = if back { (own, strong) } else { (own.lerp(red, now), strong * (1. + (BRIGHTER - 1.) * now)) };
            world.set_lamp(id, lamp)?;
            if back {
                self.turned.remove(&id);
            } else {
                self.turned.insert(id, (own, strong, now));
            }
        }
        Ok(())
    }

    /// The faint light of the place, as far as it has turned.
    pub fn air(&self, own: UnderLandLight, place: &Warren) -> UnderLandLight {
        let Some(d) = place.dark_hour().filter(|_| self.air > 0.01) else { return own };
        let red = rgb(d.color[0], d.color[1], d.color[2]);
        // In steps, so that the light of the caves is not set anew in every frame.
        let t = (self.air * 40.).round() / 40.;
        UnderLandLight { fill: own.fill.lerp(red, t * 0.9), mist: own.mist.lerp(red, t * 0.85), ..own }
    }
}

/// Whether the hour comes to a lamp at `p`: it may hang in a wall.
fn reaches(w: &Warren, p: Vec3) -> bool {
    let low = p - Vec3::Y;
    let round = [Vec3::ZERO, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z];
    // The room it hangs in decides, not the one behind the wall.
    let open = round.into_iter().map(|d| low + d * ROUND_M).find(|q| w.open((*q + Vec3::Y).to_array()) > 0.);
    open.is_some_and(|q| w.dark_at(q.to_array()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lamps_turn_with_the_hour_and_come_back_to_what_they_were() {
        let mut file: solvane_areas::dungeon::WarrenFile = serde_json::from_str(include_str!("../../../data/dungeons/hollow_sun.json")).unwrap();
        file.dark_hour = Some(
            serde_json::from_value(serde_json::json!({"every_s": 200, "lasts_s": 30, "warns_s": 6, "wings": ["The Water Clock"], "spared": ["dripstone"], "color": [255, 40, 20], "says": "a", "over": "b"})).unwrap(),
        );
        let w = Warren::new(file).unwrap();
        let mut world = World::new();
        let own = rgb(255, 200, 140);
        let [hall, spared, spell] = [(-449., 11., -1229., 0.4), (-492., 7., -1056., 0.4), (-449., 11., -1229., 0.)]
            .map(|(x, y, z, f)| world.add_lamp(Lamp::point((x, y, z), own, 4., 9.).flicker(f)).unwrap());
        let mut light = DarkLight::default();
        let feet = Vec3::new(-449., 9., -1229.);
        let mut run = |world: &mut World, from: f32| (0..240).for_each(|i| light.update(world, Some((&w, feet)), from + i as f32 / 60., 1. / 60.).unwrap());
        run(&mut world, 172.);
        let seen = |world: &World, id| world.lamp(id).unwrap().color;
        assert_ne!(seen(&world, hall), own);
        assert_eq!((seen(&world, spared), seen(&world, spell)), (own, own));
        run(&mut world, 202.);
        assert_eq!((seen(&world, hall), world.lamp(hall).unwrap().intensity), (own, 4.));
    }
}
