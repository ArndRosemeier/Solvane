//! Green sea turtles over the meadows of a lagoon. Each goes round its own
//! meadow, close over the grass, by the clock alone: it swims a stretch,
//! then grazes with its head down and hardly moves, then swims on.
use crate::land::seabed::lagoon::Pasture;
use engine::parallel::Job;
use engine::prelude::*;
use std::sync::Arc;

/// How far it goes in one round of swimming and grazing, m, and how long
/// that takes, s. It grazes for this share of it.
const STRETCH_M: f32 = 9.;
const ROUND_S: f32 = 24.;
const GRAZES: f32 = 0.45;
/// Over the ground when it swims and when it grazes, m.
const HIGH_M: [f32; 2] = [1.15, 0.42];

#[derive(Default)]
pub(super) struct Turtles {
    loading: Option<Job<EngineResult<AnimatedModel>>>,
    model: Option<Arc<AnimatedModel>>,
    homes: Vec<Pasture>,
    bodies: Vec<(EntityId, bool)>,
}

/// Where a turtle is, and whether it grazes.
fn place(home: &Pasture, time: f32) -> (Place, bool) {
    let t = time / ROUND_S + (home.seed % 97) as f32 * 0.31;
    let (rounds, part) = (t.floor(), t.fract());
    let swims = 1. - GRAZES;
    // It sets out and stops gently, and drifts a little while it eats.
    let go = |part: f32| 0.94 * engine::rng::smoothstep(0., swims, part) + 0.06 * part;
    let way = |t: f32| (t.floor() + go(t.fract())) * STRETCH_M / home.reach_m;
    let turn = way(rounds + part);
    let side = if home.seed % 2 == 0 { 1. } else { -1. };
    // An oval with a slow swell in it, so that no two rounds look alike.
    let at = |turn: f32| {
        let reach = home.reach_m * (1. + 0.16 * (turn * 2. + home.seed as f32 % 6.).sin());
        Vec2::new(turn.cos() * 1.15, turn.sin() * side * 0.85) * reach
    };
    let ahead = at(turn + 0.02) - at(turn - 0.02);
    let down = engine::rng::smoothstep(swims - 0.12, swims, part) * (1. - engine::rng::smoothstep(0.94, 1., part));
    let high = HIGH_M[0] + (HIGH_M[1] - HIGH_M[0]) * down;
    let p = at(turn);
    let place = Place::new(home.at.x + p.x, home.at.y + high + 0.05 * (time * 0.7).sin(), home.at.z + p.y)
        .with_yaw_deg(engine::flat::yaw_of(Vec3::new(ahead.x, 0., ahead.y)))
        .with_pitch_deg(13. * down)
        .with_roll_deg(-side * 7. * (1. - down))
        .with_scale(home.size);
    (place, down > 0.5)
}

impl Turtles {
    /// The turtles of the water round the swimmer: the others go.
    pub(super) fn settle(&mut self, world: &mut World, homes: Vec<Pasture>) -> EngineResult<()> {
        self.homes = homes;
        for (body, _) in self.bodies.drain(self.homes.len().min(self.bodies.len())..) {
            world.despawn(body);
        }
        if self.model.is_none() && self.loading.is_none() && !self.homes.is_empty() {
            let dir = crate::game_root().join("assets/creatures");
            let load = move || crate::character::load_model(dir.join("creature_sea_turtle.glb"), &dir);
            self.loading = Some(Job::start("sea turtle", load)?);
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
            let (at, grazes) = place(home, time);
            let clip = if grazes { "Graze" } else { "Swim" };
            if let Some((body, was)) = self.bodies.get_mut(i) {
                world.set_place(*body, at)?;
                if *was != grazes {
                    *was = grazes;
                    world.play_animation(*body, clip)?;
                }
            } else {
                let body = world.spawn_animated_shared(model.clone(), at)?;
                world.play_animation(body, clip)?;
                self.bodies.push((body, grazes));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turtle_looks_where_it_swims_and_never_jumps() {
        for seed in [4, 11] {
            let home = Pasture { seed, at: Vec3::new(3., -4., 5.), reach_m: 6., size: 1. };
            let (mut grazed, mut swam) = (0, 0);
            for t in 0..1200 {
                let [(a, eats), (b, _)] = [0., 0.05].map(|d| place(&home, t as f32 * 0.05 + d));
                let step = b.position - a.position;
                assert!(step.length() < 0.08, "it jumps {step} at {t}");
                let looks = Quat::from_rotation_y(a.yaw_degrees.to_radians()) * Vec3::Z;
                let level = step.with_y(0.);
                if level.length() > 0.01 {
                    assert!(looks.dot(level.normalize()) > 0.95, "it swims sideways at {t}");
                    swam += 1;
                }
                grazed += usize::from(eats);
                assert!(a.position.y > home.at.y + 0.3 && a.position.y < home.at.y + 1.3);
            }
            assert!(grazed > 300 && swam > 300, "{grazed} grazing, {swam} swimming");
        }
    }
}
