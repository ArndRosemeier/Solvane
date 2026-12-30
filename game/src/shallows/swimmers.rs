//! The animals of one kind round the swimmer, whose way is a function of the
//! clock: their model, read in the background once the first is near, and a
//! body for each.
use engine::parallel::Job;
use engine::prelude::*;
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Swimmers {
    loading: Option<Job<EngineResult<AnimatedModel>>>,
    model: Option<Arc<AnimatedModel>>,
    bodies: Vec<(EntityId, &'static str)>,
}

impl Swimmers {
    /// `count` of them are near: the bodies over that go. The first time any
    /// is, `file` of the creatures starts to load.
    pub(super) fn keep(&mut self, world: &mut World, count: usize, file: &'static str) -> EngineResult<()> {
        for (body, _) in self.bodies.drain(count.min(self.bodies.len())..) {
            world.despawn(body);
        }
        if self.model.is_none() && self.loading.is_none() && count > 0 {
            let dir = crate::game_root().join("assets/creatures");
            let load = move || crate::character::load_model(dir.join(file), &dir);
            self.loading = Some(Job::start(file, load)?);
        }
        Ok(())
    }

    /// Places the one numbered `i` (counted up from 0) and lets it move by
    /// `clip` at `speed`. Nothing shows before the model is there.
    pub(super) fn show(&mut self, world: &mut World, i: usize, at: Place, clip: &'static str, speed: f32) -> EngineResult<()> {
        if let Some(model) = self.loading.as_ref().and_then(Job::poll) {
            self.loading = None;
            self.model = Some(Arc::new(model.map_err(EngineError::InvalidValue)??));
        }
        let Some(model) = &self.model else { return Ok(()) };
        if let Some((body, was)) = self.bodies.get_mut(i) {
            world.set_place(*body, at)?;
            if *was != clip {
                *was = clip;
                world.play_animation(*body, clip)?;
            }
            return Ok(());
        }
        let body = world.spawn_animated_shared(model.clone(), at)?;
        world.play_animation(body, clip)?;
        world.set_animation_speed(body, speed)?;
        self.bodies.push((body, clip));
        Ok(())
    }
}
