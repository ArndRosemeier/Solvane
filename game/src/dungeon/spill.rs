//! Water that falls into a dungeon's pool: Engine's waterfall, with the foam
//! and the current it makes in the pool it lands in. It is in the world only
//! while someone can see it; its foam, drops and mist cost nothing meanwhile.
use super::{bad, StillWater};
use engine::{parallel::Job, prelude::*};
use engine_waterfalls::{ActiveFall, PreparedFall, Waterfall, WaterfallMaterial};
use std::sync::Arc;

/// Rooms are smaller than this, and rock hides what lies further off.
const SEEN_M: f32 = 70.;

/// A fall with its first sheet built, ready for the world.
#[derive(engine_shelf::Keep)]
pub(super) struct Prepared {
    recipe: Waterfall,
    fall: PreparedFall,
}

impl Prepared {
    pub(super) fn new(recipe: Waterfall) -> EngineResult<Self> {
        Ok(Self { recipe, fall: recipe.prepare()? })
    }

    pub(super) fn spawn(self, water: Arc<WaterfallMaterial>) -> Spill {
        Spill { recipe: self.recipe, water, ready: Some(self.fall), active: None, loading: None }
    }
}

/// Lets the falls foam in the pools they land in, all of one pool's at once.
/// One that should land in a pool and finds none is a mistake in the room
/// that laid it.
pub(super) fn foam(falls: &[Waterfall], pools: &mut [StillWater]) -> EngineResult<()> {
    let mut into = vec![vec![]; pools.len()];
    for fall in falls.iter().filter(|f| f.ends.pool_below) {
        let at = fall.impact()?;
        let k = (pools.iter())
            .position(|p| p.surface_at(at.x, at.z).is_some_and(|y| (y - at.y).abs() <= 0.05))
            .ok_or_else(|| bad(format!("water falls to {at} and no pool lies there")))?;
        into[k].push(*fall);
    }
    for (pool, falls) in pools.iter_mut().zip(into).filter(|(_, falls)| !falls.is_empty()) {
        *pool = Waterfall::join_pool(pool.clone(), &falls, &[], |_| (Vec2::ZERO, 0.))?;
    }
    Ok(())
}

pub struct Spill {
    recipe: Waterfall,
    water: Arc<WaterfallMaterial>,
    ready: Option<PreparedFall>,
    active: Option<ActiveFall>,
    loading: Option<Job<EngineResult<PreparedFall>>>,
}

impl Spill {
    /// Shown to an eye in its room or in sight of it.
    pub fn sync(&mut self, world: &mut World) -> EngineResult<()> {
        let near = world.camera().eye().distance_squared(self.recipe.lip) < SEEN_M * SEEN_M;
        self.show(world, near)
    }

    /// Taking a fall away consumes its handle, with the two spray emitters:
    /// it is built again on a worker only when someone comes back.
    pub(super) fn show(&mut self, world: &mut World, visible: bool) -> EngineResult<()> {
        if !visible {
            if let Some(active) = self.active.take() {
                active.remove(world);
            }
            return Ok(());
        }
        if self.active.is_some() {
            return Ok(());
        }
        if let Some(job) = &self.loading {
            if let Some(result) = job.poll() {
                self.ready = Some(result.map_err(bad)??);
                self.loading = None;
            }
        } else if let Some(fall) = self.ready.take() {
            self.active = Some(self.water.install(world, fall)?);
        } else {
            let fall = self.recipe;
            self.loading = Some(Job::start("falling water", move || fall.prepare()).map_err(bad)?);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falling_water_lands_in_a_pool_or_is_refused() {
        let pool = || StillWater::fill(1., Vec2::splat(-3.), Vec2::splat(3.), 0.5, |_, _| Some(0.)).unwrap();
        let fall = |y: f32| Waterfall {
            lip: Vec3::new(0., 4., y),
            direction: Vec2::X,
            width: 1.2,
            drop_m: 3.,
            speed: 1.,
            seed: 1,
            ends: engine_waterfalls::Ends::POOLS,
        };
        let mut pools = [pool()];
        foam(&[fall(0.)], &mut pools).unwrap();
        assert!(foam(&[fall(9.)], &mut pools).is_err());
        let mut on_a_wheel = fall(9.);
        on_a_wheel.ends.pool_below = false;
        foam(&[on_a_wheel], &mut pools).unwrap();
    }
}
