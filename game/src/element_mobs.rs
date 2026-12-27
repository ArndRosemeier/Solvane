//! Wild creatures made of their element (the flame elementals of Bel-Khaz, the
//! tidal ones of the wreck): the same bodies as the summons (`element_body`),
//! moved by what the mob does. Their file only lends its clip timings.
use crate::element_body::{Drive, ElementBody, Summons};
use crate::encounters::ModelLook;
use engine::prelude::*;

pub struct WildElement {
    figure: String,
    body: ElementBody,
    time: f32,
    /// Seconds since its strike began, while one plays.
    strike: Option<f32>,
}

/// Where the mob is and what it does this frame.
pub struct Now {
    pub feet: Vec3,
    pub yaw_deg: f32,
    pub height_m: f32,
    /// One of the nearest ([`nearest`]): the others show no body.
    pub near: bool,
    /// Until the blow that kills it has landed.
    pub standing: bool,
    pub hit_s: f32,
    pub dt: f32,
    pub seed: u32,
}

/// How many bodies of an element are drawn at once. A body of fire takes some
/// forty of the 1024 volumes Engine draws, and the spells of a fight need theirs.
const DRAWN: usize = 16;

/// How far off the camera an elemental may stand to be drawn, from how far
/// off each of them is: so many go in, no matter how many there are.
pub fn nearest(mut off_m: Vec<f32>) -> f32 {
    if off_m.len() <= DRAWN {
        return f32::INFINITY;
    }
    off_m.sort_by(f32::total_cmp);
    off_m[DRAWN - 1]
}

impl WildElement {
    /// For a model that names a `figure`. Its file is never drawn.
    pub fn of(world: &mut World, look: &ModelLook, entity: EntityId) -> EngineResult<Option<Self>> {
        let Some(figure) = look.figure.clone() else {
            return Ok(None);
        };
        world.set_unseen(entity, true)?;
        Ok(Some(Self { figure, body: ElementBody::default(), time: 0.0, strike: None }))
    }

    pub(crate) fn aloft(self) -> Self {
        Self { body: ElementBody::aloft(), ..self }
    }

    pub fn update(&mut self, world: &mut World, looks: &Summons, entity: EntityId, now: &Now) -> EngineResult<()> {
        if !now.near {
            self.body.reset(world);
            return Ok(());
        }
        let look = &looks.bodies[&self.figure];
        self.time += now.dt;
        let striking = world.anim_state(entity) == Some("attack");
        self.strike = striking.then(|| self.strike.map_or(0.0, |s| s + now.dt));
        self.body.update(
            world,
            look,
            &Drive {
                feet: now.feet,
                yaw_deg: now.yaw_deg,
                size: now.height_m / look.height_m,
                alive: now.standing,
                strike_s: self.strike,
                hit_s: now.hit_s,
                time: self.time,
                dt: now.dt,
                seed: now.seed,
            },
        )
    }

    pub fn remove(&mut self, world: &mut World) {
        self.body.remove(world);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crowd_of_elementals_fits_what_engine_draws() {
        assert_eq!(nearest(vec![90.0; DRAWN]), f32::INFINITY);
        let crowd: Vec<f32> = (0..40).rev().map(|i| i as f32).collect();
        let far = nearest(crowd.clone());
        assert_eq!(crowd.iter().filter(|&&d| d <= far).count(), DRAWN);
        // Forty volumes and two liquids each, and room for the spells.
        assert!(DRAWN * 40 < engine::MAX_FX_VOLUMES * 3 / 4);
        assert!(DRAWN * 2 < engine::MAX_FX_LIQUIDS * 3 / 4);
    }

    #[test]
    fn every_creature_of_an_element_has_its_body() {
        let data = solvane_base::repo::data();
        let looks = crate::encounters::CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let summons = Summons::load(&data.join("looks/summons.json")).unwrap();
        let mut seen = 0;
        for (id, look) in looks.models.iter().filter(|(_, l)| l.figure.is_some()) {
            let figure = look.figure.as_ref().unwrap();
            let body = summons.bodies.get(figure).unwrap_or_else(|| panic!("{id}: no body {figure}"));
            assert_eq!(look.height_m, Some(body.height_m), "{id}: its name hangs over a body of another height");
            let mut world = World::new();
            let entity = world.spawn_pivot(Place::new(0.0, 0.0, 0.0));
            // A pivot is no model to hide: the body alone.
            let mut wild = WildElement { figure: figure.clone(), body: ElementBody::default(), time: 0.0, strike: None };
            let mut now = Now { feet: Vec3::ZERO, yaw_deg: 0.0, height_m: 2.0, near: true, standing: true, hit_s: 0.4, dt: 0.1, seed: 1 };
            for _ in 0..12 {
                wild.update(&mut world, &summons, entity, &now).unwrap();
            }
            assert!(!world.fx_volumes().is_empty() || !world.fx_liquids().is_empty(), "{id} shows nothing");
            now.standing = false;
            for _ in 0..30 {
                wild.update(&mut world, &summons, entity, &now).unwrap();
            }
            assert!(world.fx_volumes().is_empty() && world.fx_liquids().is_empty(), "{id} leaves its body behind");
            seen += 1;
        }
        assert!(seen >= 5);
    }
}
