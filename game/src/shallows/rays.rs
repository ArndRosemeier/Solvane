//! Manta rays in the open water beside a drop-off. Each glides round and
//! round out there, tilted into its turn, by the clock alone.
use crate::land::seabed::coral::Deep;
use engine::parallel::Job;
use engine::prelude::*;
use std::sync::Arc;

/// How fast one glides, m/s, and how wide its round is, m.
const GLIDES: f32 = 1.7;
const ROUND_M: f32 = 9.5;
/// Its round lies this far out from the shoal's place, and this much higher.
const OUT_M: f32 = 11.;
const UP_M: f32 = 3.4;
/// How far it leans into its turn.
const LEAN_DEG: f32 = 14.;

#[derive(Default)]
pub(super) struct Rays {
    loading: Option<Job<EngineResult<AnimatedModel>>>,
    model: Option<Arc<AnimatedModel>>,
    homes: Vec<Deep>,
    bodies: Vec<EntityId>,
}

/// Where a ray is on its round.
fn place(home: &Deep, time: f32) -> Place {
    let turn = time * GLIDES / ROUND_M + (home.seed % 628) as f32 * 0.01;
    let (s, c) = turn.sin_cos();
    let middle = home.at + Vec3::new(home.out.x, 0., home.out.y) * OUT_M + Vec3::Y * (UP_M + 0.5 * (time * 0.21).sin());
    let at = middle + Vec3::new(c, 0., s) * ROUND_M;
    Place::new(at.x, at.y, at.z).with_yaw_deg(engine::flat::yaw_of(Vec3::new(-s, 0., c))).with_roll_deg(LEAN_DEG)
}

impl Rays {
    /// The rays of the water round the swimmer: the others go.
    pub(super) fn settle(&mut self, world: &mut World, homes: Vec<Deep>) -> EngineResult<()> {
        self.homes = homes;
        for body in self.bodies.drain(self.homes.len().min(self.bodies.len())..) {
            world.despawn(body);
        }
        if self.model.is_none() && self.loading.is_none() && !self.homes.is_empty() {
            let dir = crate::game_root().join("assets/creatures");
            let load = move || crate::character::load_model(dir.join("creature_manta_ray.glb"), &dir);
            self.loading = Some(Job::start("manta ray", load)?);
        }
        Ok(())
    }

    pub(super) fn update(&mut self, world: &mut World, time: f32) -> EngineResult<()> {
        if let Some(model) = self.loading.as_ref().and_then(Job::poll) {
            self.loading = None;
            self.model = Some(Arc::new(model.map_err(EngineError::InvalidValue)??));
        }
        let Some(model) = &self.model else { return Ok(()) };
        for (i, home) in self.homes.iter().enumerate() {
            let at = place(home, time);
            if let Some(body) = self.bodies.get(i) {
                world.set_place(*body, at)?;
            } else {
                let body = world.spawn_animated_shared(model.clone(), at)?;
                world.play_animation(body, "Swim")?;
                self.bodies.push(body);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_looks_where_it_glides_and_leans_into_its_turn() {
        let home = Deep { seed: 7, at: Vec3::new(3., -10., 5.), out: Vec2::X };
        for t in 0..40 {
            let [a, b] = [0., 0.05].map(|d| place(&home, t as f32 + d));
            let way = (b.position - a.position).with_y(0.).normalize();
            let matrix = a.to_matrix();
            assert!(way.dot(matrix.transform_vector3(Vec3::Z)) > 0.99);
            // Its back looks to the middle of the round.
            let middle = home.at + Vec3::X * OUT_M - a.position;
            assert!(matrix.transform_vector3(Vec3::Y).dot(middle.with_y(0.)) > 0.);
        }
    }
}
