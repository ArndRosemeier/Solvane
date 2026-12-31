//! A sleeping sentry follows the same fight and leash as any other mob.
//! Mutate its animation only via Awakening::drive.
use super::*;
use crate::{encounters::Awakening, host::Mob};
use solvane_rules::fight::Unit;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Watch {
    Home,
    Fighting,
    Returning,
    Dead,
}

impl Watch {
    fn of(mob: &Mob, unit: &Unit) -> Self {
        if !unit.alive() {
            Self::Dead
        } else if mob.returning {
            Self::Returning
        } else if unit.engaged() {
            Self::Fighting
        } else {
            Self::Home
        }
    }
}

impl CreatureModels {
    /// A guest joining a chase sees the already alert sentry.
    /// `bare`: it came without a weapon ([`super::arms::Hands`]).
    pub fn mob_graph(&self, model: &str, bare: bool, mob: &Mob, unit: &Unit) -> AnimGraph {
        let mut g = self.watch_graph(model, bare, Watch::of(mob, unit));
        gets_up::begin(&mut g, unit);
        g
    }

    fn watch_graph(&self, model: &str, bare: bool, watch: Watch) -> AnimGraph {
        let mut g = self.graph_with(model, bare);
        if self.looks.models[model].awakening.is_some() && watch == Watch::Home {
            g.start = "perch".into();
        }
        g
    }
}

const WINGS: &str = "wake_wings";

impl Awakening {
    pub(super) fn install(&self, g: AnimGraph) -> AnimGraph {
        // Death and attack already have priority. On a chase the feet can
        // take over immediately, while the wings finish the same clip.
        g.state(AnimState::looped("perch", self.perch.clone()).lifeless())
            .state(AnimState::once("wake", self.wake.clone()).then("idle"))
            .transition("perch", "wake", When::trigger("rouse"))
            .blend(0.02)
            .transition("idle", "perch", When::trigger("settle"))
            .blend(0.6)
            // On its rounds it walks, and it stands like a statue wherever it stops.
            .transition("perch", "walk", When::above("speed", STAND_MPS + 0.1))
            .blend(0.5)
    }

    pub fn show(
        &self,
        world: &mut World,
        entity: EntityId,
        mob: &Mob,
        unit: &Unit,
    ) -> EngineResult<()> {
        self.drive(world, entity, Watch::of(mob, unit))
    }

    fn drive(&self, world: &mut World, entity: EntityId, watch: Watch) -> EngineResult<()> {
        match (watch, world.anim_state(entity)) {
            (Watch::Fighting, Some("perch")) => {
                world.anim_trigger(entity, "rouse")?;
                let Some([left, right]) = self.wings.clone() else { return Ok(()) };
                world.play_layer(
                    entity,
                    WINGS,
                    &self.wake,
                    LayerPlay::once()
                        .from_joint(left)
                        .from_joint(right)
                        .fade_in(0.0)
                        .fade_out(0.16),
                )
            }
            (Watch::Home, Some("idle")) => {
                if self.wings.is_some() {
                    world.stop_layer(entity, WINGS, 0.1)?;
                }
                world.anim_trigger(entity, "settle")
            }
            (Watch::Dead, Some(state)) if state != "death" && self.wings.is_some() => world.stop_layer(entity, WINGS, 0.0),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::anim::{AnimationClip, Skeleton};

    // Exercise the real graph with a three-joint rig, without loading assets or a map.
    #[test]
    fn sentry_wakes_once_yields_to_combat_and_resets_only_at_home() -> EngineResult<()> {
        let looks = CreatureLooks::load(
            &solvane_base::repo::data().join("looks/creatures.json"),
        )
        .unwrap();
        let id = looks.models_of("stone_gargoyle").unwrap()[0].clone();
        let a = looks.models[&id].awakening.as_ref().unwrap();
        for model in looks.models_of("stone_gargoyle").unwrap() {
            assert_eq!(looks.models[model].awakening.as_ref(), Some(a));
        }
        let model = Arc::new(AnimatedModel {
            meshes: vec![],
            skeleton: Skeleton {
                joint_names: vec!["root".into(), "wing1.L".into(), "wing1.R".into()],
                parents: vec![None, Some(0), Some(0)],
                inverse_bind: vec![Mat4::IDENTITY; 3],
                joint_node_indices: vec![0, 1, 2],
                root_transforms: vec![Mat4::IDENTITY; 3],
            },
            bind_local: vec![(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE); 3],
            clips: ["Idle", "Walk", "Run", "Attack", "Death", "Perch", "Wake"]
                .into_iter()
                .map(|name| AnimationClip {
                    name: name.into(),
                    duration: 1.4,
                    channels: vec![Default::default(); 3].into(),
                })
                .collect(),
            morph_targets: vec![],
            colliders: vec![],
            cloth: None,
        });
        let cm = CreatureModel {
            hands: None,
            rig: Arc::new(LifeRig::of(&model)),
            model: model.clone(),
            walk_mps: 1.0,
            run_mps: 4.0,
            scale: 1.0,
            hit_s: 0.4,
            height_m: 2.0,
            girth_m: 0.5,
            life: vec![],
            clips: looks.clips.clone(),
            lively: None,
            stands: Stands::default(),
            swims: swims::Swims::paddling(&looks.clips.walk, 4.0),
            climbs: climbs::Climbs::Upright,
            blows: vec![looks.clips.attack.clone()],
            deaths: one_death(&looks.clips),
        };
        let models = CreatureModels {
            models: BTreeMap::from([(id.clone(), cm)]),
            looks,
        };
        assert_eq!(models.watch_graph(&id, false, Watch::Fighting).start, "idle");
        let a = models.looks.models[&id].awakening.as_ref().unwrap();
        let mut world = World::new();
        let e = world.spawn_animated_shared(model, Place::new(0.0, 0.0, 0.0))?;
        world.set_anim_graph(e, models.watch_graph(&id, false, Watch::Home))?;
        let step = |w: &mut World, watch: Watch, speed, state: &str| -> EngineResult<()> {
            w.set_anim_flag(e, "dead", watch == Watch::Dead)?;
            w.set_anim_value(e, "speed", speed)?;
            a.drive(w, e, watch)?;
            w.tick_animations(0.05);
            assert_eq!(w.anim_state(e), Some(state));
            Ok(())
        };
        for _ in 0..32 {
            step(&mut world, Watch::Home, 0.0, "perch")?;
        }
        step(&mut world, Watch::Fighting, 4.0, "wake")?;
        step(&mut world, Watch::Fighting, 4.0, "run")?;
        assert!(world.layer_weight(e, WINGS)? > 0.9);
        step(&mut world, Watch::Fighting, 0.0, "idle")?;
        for _ in 0..40 {
            step(&mut world, Watch::Fighting, 0.0, "idle")?;
        }
        assert_eq!(world.layer_weight(e, WINGS)?, 0.0);
        step(&mut world, Watch::Returning, 0.0, "idle")?;
        step(&mut world, Watch::Home, 0.0, "perch")?;
        step(&mut world, Watch::Home, 1.0, "walk")?;
        for _ in 0..8 {
            step(&mut world, Watch::Home, 1.0, "walk")?;
        }
        step(&mut world, Watch::Home, 0.0, "idle")?;
        step(&mut world, Watch::Home, 0.0, "perch")?;
        world.anim_trigger(e, "attack")?;
        step(&mut world, Watch::Fighting, 0.0, "attack")?;
        assert!(world.layer_weight(e, WINGS)? > 0.9);
        step(&mut world, Watch::Dead, 0.0, "death")?;
        assert_eq!(world.layer_weight(e, WINGS)?, 0.0);
        Ok(())
    }

    #[test]
    fn sentry_triggers_belong_to_the_animation_driver() {
        let main = concat!(include_str!("../main.rs"), include_str!("../play_loop.rs"));
        assert!(main.contains("creature_models.mob_graph("));
        assert!(main.contains("look.awakening"));
        for source in [
            main,
            include_str!("../bodies.rs"),
            include_str!("../pets.rs"),
        ] {
            for trigger in ["\"rouse\"", "\"settle\"", "\"wake_wings\""] {
                assert!(!source.contains(trigger));
            }
        }
    }
}
