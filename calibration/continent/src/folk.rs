//! `CONT_VIEW=folk CONT_FOLK=<camp>,<camp>...`: who lives in the open land, standing where they
//! live (the start of a camp's id, a creature in it, or `silk` for whoever hangs on a thread;
//! `sap_boiler:3` takes the first three of a kind, else two). `walking_hive@7400/-1650` sets one
//! creature down there by itself, `@7400/-1650` looks at the bare place, `@7400/-1650/7380/-1640` from the
//! second spot.
//! Each camp is seen from far (`CONT_FOLK_M`, 40) and from close (a third of it),
//! `CONT_HERO_FRAMES` frames a view. The way in is where the ground is open.
use super::{bad, num, root, setting};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::life::walk_ok;
use solvane_game::bodies::growth::Growths;
use solvane_game::bodies::hangs::{By, Hung, Threads};
use solvane_game::bodies::CreatureModels;
use solvane_game::encounters::{Camp, CreatureLooks};
use solvane_game::fx_bodies::{FxBody, Medium};
use solvane_rules::Rules;
use std::path::Path;

pub struct Folk {
    camps: Vec<Camp>,
    /// Where one stands to look at each, if it was said.
    from: Vec<Option<[f32; 2]>>,
    models: CreatureModels,
    rules: Rules,
    /// Whoever stands there, by model: what glows or drifts round them.
    bodies: Vec<(EntityId, String, Place, FxBody)>,
}

/// One creature, or nobody, at `x/z`.
fn alone(camps: &[Camp], who: &str, spot: &str) -> EngineResult<(Camp, Option<[f32; 2]>)> {
    let two: Vec<f32> = spot.split('/').filter_map(|n| n.trim().parse().ok()).collect();
    let (&[x, z, ref eye @ ..], Some(like)) = (&two[..], camps.first()) else { return Err(bad(format!("CONT_FOLK: {who}@x/z"))) };
    let mut camp = Camp { id: format!("{who}@"), at: [x, z], ..like.clone() };
    camp.mobs.truncate(usize::from(!who.is_empty()));
    for mob in &mut camp.mobs {
        (mob.creature, mob.at, mob.hangs) = (who.into(), [0.; 2], None);
    }
    Ok((camp, eye.first_chunk().copied()))
}

impl Folk {
    /// Those `CONT_FOLK` names.
    pub fn load(data: &Path, camps: &[Camp]) -> EngineResult<Self> {
        let wanted = setting("CONT_FOLK").ok_or_else(|| bad("CONT_FOLK: the camps to look at"))?;
        let (mut chosen, mut from) = (vec![], vec![]);
        for want in wanted.split(',').map(str::trim) {
            if let Some((who, spot)) = want.split_once('@') {
                let (camp, eye) = alone(camps, who, spot)?;
                chosen.push(camp);
                from.push(eye);
                continue;
            }
            let (id, most) = want.split_once(':').map_or((want, 2), |(id, n)| (id, n.parse().unwrap_or(2)));
            let of: Vec<_> = camps.iter().filter(|c| {
                let hung = id == "silk" && c.mobs.iter().any(|m| m.hangs.as_ref().is_some_and(|h| h.silk().is_some()));
                hung || c.id.starts_with(id) || c.mobs.iter().any(|m| m.creature == id)
            }).collect();
            if of.is_empty() {
                return Err(bad(format!("CONT_FOLK: nobody of {id}")));
            }
            println!("folk: {} of {id}: {:?}", of.len(), of.iter().map(|c| (&c.id, c.at)).collect::<Vec<_>>());
            chosen.extend(of.into_iter().take(most).cloned());
            from.resize(chosen.len(), None);
        }
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).map_err(bad)?;
        let ids: Vec<String> = chosen.iter().flat_map(|c| c.mobs.iter().map(|m| m.creature.clone())).collect();
        let game = root().join("../../game");
        let models = CreatureModels::load(&game.join("assets/creatures"), &game.join("../assets"), looks, &ids)?;
        Ok(Self { camps: chosen, from, models, rules: Rules::load(data).map_err(bad)?, bodies: vec![] })
    }

    pub fn spawn(&mut self, world: &mut World, ground: &dyn Fn([f32; 2]) -> f32) -> EngineResult<()> {
        let (mut threads, mut growths) = (Threads::default(), Growths::default());
        for (i, (camp, mob)) in (1..).zip(self.camps.iter().flat_map(|c| c.mobs.iter().map(move |m| (c, m)))) {
            let at = [camp.at[0] + mob.at[0], camp.at[1] + mob.at[1]];
            let name = self.models.looks.models_of(&mob.creature).map_err(bad)?[0].clone();
            let m = &self.models.models[&name];
            let floor = ground(at);
            let place = Place::new(at[0], floor, at[1]).with_yaw_deg(mob.yaw_deg).with_scale(m.scale);
            let silk = mob.hangs.as_ref().and_then(|h| h.silk());
            let place = match silk {
                Some(high) => {
                    let roof = || Some(floor + high + m.height_m);
                    Hung::default().pose(world, &mut threads, (&self.rules.ai.hangs, By::Silk), (i, true), place, m.height_m, 0., roof)?
                }
                None => place,
            };
            let body = world.spawn_animated_shared(m.model.clone(), place)?;
            world.set_anim_graph(body, self.models.graph(&name))?;
            if let Some(growth) = &self.models.looks.models[&name].grows {
                let mut growing = true;
                while growing {
                    growths.grow(world, body, &m.model, growth, &mut growing, &mut vec![])?;
                }
            }
            self.bodies.push((body, name, place, FxBody::default()));
        }
        Ok(())
    }

    /// Every frame: the lights and mists they carry, at their full strength at once.
    pub fn shine(&mut self, world: &mut World, time: f32) -> EngineResult<()> {
        for (i, (body, name, place, fx)) in self.bodies.iter_mut().enumerate() {
            let look = &self.models.looks.models[name];
            let medium = Medium { volumes: &look.volumes, ghost: look.ghost.as_ref() };
            let scale = self.models.models[name].scale;
            fx.update(world, *body, medium, place.position, place.yaw_degrees, scale, true, time, 10., i as u32)?;
        }
        Ok(())
    }

    /// Eye and what it looks at in this frame.
    pub fn view(&self, c: &Continent, frame: u64, ground: &dyn Fn([f32; 2]) -> f32) -> (Vec3, Vec3) {
        let k = (frame.saturating_sub(1) / num("CONT_HERO_FRAMES", 40.).max(1.) as u64) as usize;
        let which = (k / 2) % self.camps.len();
        let camp = &self.camps[which];
        let away = num("CONT_FOLK_M", 40.) / if k % 2 == 0 { 1. } else { 3. };
        // The side from which most of the way is open.
        let from = |turn: usize, m: f32| {
            let (s, cos) = (turn as f32 * std::f32::consts::TAU / 16.).sin_cos();
            [camp.at[0] + s * m, camp.at[1] + cos * m]
        };
        let open = |turn: usize| (1..=8).filter(|i| walk_ok(c, from(turn, away * *i as f32 / 8.), None)).count();
        let turn = (0..16).max_by_key(|t| open(*t)).unwrap_or(0);
        let eye = self.from[which].unwrap_or_else(|| from(turn, away));
        let high = camp.mobs.iter().filter_map(|m| m.hangs.as_ref()?.silk()).fold(1.2, f32::max);
        (Vec3::new(eye[0], ground(eye) + 1.8, eye[1]), Vec3::new(camp.at[0], ground(camp.at) + high * 0.6, camp.at[1]))
    }
}
