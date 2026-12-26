//! The whale and her calf that live over a wide valley of the sea
//! (`land::seabed::valley`). They go up one side of it and down the other, by
//! the clock alone. The pod that passes the coasts is an event of its own
//! (`crate::events::whales`).
use crate::land::seabed::valley::Round;
use engine::parallel::Job;
use engine::prelude::*;
use std::f32::consts::PI;
use std::sync::Arc;

/// How fast they swim, m/s, and how far under the surface their middle is.
const SWIMS: f32 = 1.5;
const DEEP_M: f32 = 6.;
/// The model's length, and its middle over its origin, m.
const MODEL_LONG_M: f32 = 14.;
const MODEL_MIDDLE_M: f32 = 2.6;
/// How far one leans into a turn.
const LEAN_DEG: f32 = 9.;

/// How long one is, how far it swims behind the first, how much nearer to
/// the middle of the round, and how much lower.
struct Own {
    long_m: f32,
    behind_m: f32,
    inside_m: f32,
    under_m: f32,
}
const FAMILY: [Own; 2] = [
    Own { long_m: 12.5, behind_m: 0., inside_m: 0., under_m: 0. },
    Own { long_m: 5.6, behind_m: 4.2, inside_m: 4.4, under_m: 1.1 },
];

#[derive(Default)]
pub(super) struct Whales {
    loading: Option<Job<EngineResult<AnimatedModel>>>,
    model: Option<Arc<AnimatedModel>>,
    rounds: Vec<Round>,
    bodies: Vec<EntityId>,
}

/// Where the round is `along` metres from its start: to the side and ahead,
/// the way it goes there, radians, and how much it turns, 0 to 1.
fn on_round(r: &Round, along: f32) -> ([f32; 2], f32, f32) {
    let (straight, bend) = (2. * r.half_m, PI * r.turn_m);
    let whole = 2. * (straight + bend);
    let s = along.rem_euclid(whole);
    // The second half is the first one turned round.
    let (s, back) = if s < 0.5 * whole { (s, 1.) } else { (s - 0.5 * whole, -1.) };
    let (at, way, turns) = if s < straight {
        // It leans over into a turn before it begins, and out of it after.
        let to_bend = (straight - s).min(s);
        ([r.turn_m, s - r.half_m], 0., 0.5 * (1. - to_bend / 8.).max(0.))
    } else {
        let a = (s - straight) / r.turn_m;
        let from_end = (s - straight).min(0.5 * whole - s);
        ([r.turn_m * a.cos(), r.half_m + r.turn_m * a.sin()], -a, 0.5 + 0.5 * (from_end / 8.).min(1.))
    };
    (at.map(|v| v * back), if back > 0. { way } else { way + PI }, turns)
}

/// Where one of them is.
fn place(r: &Round, own: &Own, time: f32) -> Place {
    // (Nearer to the middle the bends are shorter: it is measured on the
    // first one's round, so that the calf keeps beside its mother.)
    let ([side, ahead], way, turns) = on_round(r, time * SWIMS - own.behind_m);
    let (s, c) = way.sin_cos();
    let left = Vec2::new(c, -s) * -own.inside_m;
    let [x, z] = engine::flat::Frame::new([r.middle.x, r.middle.z], r.yaw_deg).to_world([side + left.x, ahead + left.y]);
    let sway = time * 0.09 - own.behind_m * 0.3;
    let deep = DEEP_M + own.under_m + 0.8 * sway.sin();
    let scale = own.long_m / MODEL_LONG_M;
    Place::new(x, r.middle.y - deep - MODEL_MIDDLE_M * scale, z)
        .with_yaw_deg(r.yaw_deg + way.to_degrees())
        .with_pitch_deg(2.6 * sway.cos())
        .with_roll_deg(LEAN_DEG * turns)
        .with_scale(scale)
}

impl Whales {
    /// Those that can be seen from where the swimmer is: the others go.
    pub(super) fn settle(&mut self, world: &mut World, rounds: Vec<Round>) -> EngineResult<()> {
        self.rounds = rounds;
        let kept = self.rounds.len() * FAMILY.len();
        for body in self.bodies.drain(kept.min(self.bodies.len())..) {
            world.despawn(body);
        }
        if self.model.is_none() && self.loading.is_none() && kept > 0 {
            let dir = crate::game_root().join("assets/creatures");
            let load = move || crate::character::load_model(dir.join("creature_great_whale.glb"), &dir);
            self.loading = Some(Job::start("whale and calf", load)?);
        }
        Ok(())
    }

    pub(super) fn update(&mut self, world: &mut World, time: f32) -> EngineResult<()> {
        if let Some(model) = self.loading.as_ref().and_then(Job::poll) {
            self.loading = None;
            self.model = Some(Arc::new(model.map_err(EngineError::InvalidValue)??));
        }
        let Some(model) = &self.model else { return Ok(()) };
        let all = self.rounds.iter().flat_map(|r| FAMILY.iter().map(move |own| (r, own)));
        for (i, (round, own)) in all.enumerate() {
            let at = place(round, own, time);
            if let Some(body) = self.bodies.get(i) {
                world.set_place(*body, at)?;
            } else {
                let body = world.spawn_animated_shared(model.clone(), at)?;
                world.play_animation(body, "Swim")?;
                // The greater the slower.
                world.set_animation_speed(body, (MODEL_LONG_M / own.long_m).sqrt())?;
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
    fn a_whale_and_her_calf_go_round_without_a_jump_and_side_by_side() {
        let r = Round { middle: Vec3::new(9., 0., 4.), yaw_deg: 33., half_m: 40., turn_m: 15. };
        let whole = (2. * (2. * r.half_m + PI * r.turn_m) / SWIMS) as i32;
        for t in 0..2 * whole {
            let t = t as f32 * 0.5 + 0.13;
            let both = FAMILY.each_ref().map(|own| [0., 0.05].map(|d| place(&r, own, t + d)));
            for ([a, b], own) in both.iter().zip(&FAMILY) {
                let step = b.position - a.position;
                assert!(step.length() < 0.1, "it jumps {step} at {t}");
                let looks = Quat::from_rotation_y(a.yaw_degrees.to_radians()) * Vec3::Z;
                assert!(looks.dot(step.with_y(0.).normalize()) > 0.97, "{} m long, it swims sideways at {t}", own.long_m);
                assert!((a.roll_degrees - b.roll_degrees).abs() < 0.6, "it rolls over at {t}");
                assert!(a.position.y < -4. && a.position.y > -10.5);
            }
            let apart = both[0][0].position.distance(both[1][0].position);
            assert!((4.0..8.5).contains(&apart), "{apart} m apart at {t}");
        }
    }
}
