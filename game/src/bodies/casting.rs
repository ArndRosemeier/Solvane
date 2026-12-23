//! A creature that shows its casts: it holds one clip while it casts and
//! throws the spell with another. Any model may name the two (`cast` in
//! data/looks/creatures.json); one that does not strikes when its spell lands.
use super::*;
use crate::encounters::CastClips;

const HOLD: &str = "casting";
const RELEASE: &str = "release";

impl CastClips {
    /// After death and attack, which keep their priority; before the camp
    /// acts, so a caster gets up from the fire to cast.
    pub(super) fn install(&self, g: AnimGraph) -> AnimGraph {
        g.state(AnimState::looped(HOLD, self.hold.clone()))
            .state(AnimState::once(RELEASE, self.release.clone()).then("idle"))
            .transition_any(RELEASE, When::trigger(RELEASE))
            .blend(0.08)
            .transition_any(HOLD, When::all([When::flag(HOLD, true), When::below("speed", STAND_MPS)]))
            .blend(0.35)
            .transition(HOLD, "idle", When::flag(HOLD, false))
            .blend(0.3)
    }

    /// Every frame: whether its unit is casting now.
    pub fn show(&self, world: &mut World, entity: EntityId, casting: bool) -> EngineResult<()> {
        world.set_anim_flag(entity, HOLD, casting)
    }
}

/// A mob used an ability: the end of the cast it held, or a blow.
pub fn show_use(world: &mut World, entity: EntityId) -> EngineResult<()> {
    let held = world.anim_state(entity) == Some(HOLD);
    world.anim_trigger(entity, if held { RELEASE } else { "attack" })
}

#[cfg(test)]
mod tests {
    use crate::bodies::awakening::tests::{stub, stub_body};
    use super::*;

    #[test]
    fn a_caster_holds_its_cast_then_throws_it_and_only_strikes_with_a_blow() -> EngineResult<()> {
        let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
        let id = looks.models_of("magister_malveron").unwrap()[0].clone();
        let clips = ["Idle", "Walk", "Run", "Attack", "Death", "Raise", "Slam"];
        let model = stub(&["root"], &clips);
        let models = CreatureModels {
            models: BTreeMap::from([(id.clone(), stub_body(model.clone(), &looks))]),
            looks,
        };
        let cast = models.looks.models[&id].cast.as_ref().unwrap();
        let mut world = World::new();
        let e = world.spawn_animated_shared(model, Place::new(0.0, 0.0, 0.0))?;
        world.set_anim_graph(e, models.graph(&id))?;
        let step = |w: &mut World, casting, dead, state: &str| -> EngineResult<()> {
            w.set_anim_flag(e, "dead", dead)?;
            w.set_anim_value(e, "speed", 0.0)?;
            cast.show(w, e, casting)?;
            w.tick_animations(0.05);
            assert_eq!(w.anim_state(e), Some(state));
            Ok(())
        };
        step(&mut world, false, false, "idle")?;
        for _ in 0..60 {
            step(&mut world, true, false, HOLD)?;
        }
        show_use(&mut world, e)?;
        step(&mut world, false, false, RELEASE)?;
        for _ in 0..40 {
            world.tick_animations(0.05);
        }
        // An instant or a swing is a blow; a cast that is broken off throws nothing.
        show_use(&mut world, e)?;
        step(&mut world, false, false, "attack")?;
        step(&mut world, true, false, HOLD)?;
        step(&mut world, false, false, "idle")?;
        step(&mut world, true, false, HOLD)?;
        step(&mut world, false, true, "death")
    }
}
