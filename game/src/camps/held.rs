//! What one sees from outside of who holds a place that changes hands
//! (`sign` of a holder, `data/areas/signs/`): their things on the ground, and
//! the fire and the smoke that burn while one of them lives. A place where
//! nobody is keeps what the last ones left.
//!
//! Others move in only while no player is within `ai.json` `holders.change_m`
//! (`host_holders.rs`), and everything here is gone before that, so nobody
//! sees one set turn into another.

use super::{prop_file, smoke_over, CampFire, Hue};
use crate::host::Host;
use crate::pieces::{Pieces, Share};
use crate::prop_bodies::{soft, PropBodies};
use engine::parallel::Job;
use engine::prelude::*;
use engine::solids::SolidsId;
use solvane_areas::continent::Continent;
use solvane_areas::life::signs::{Burns, Lies, Sign};
use std::collections::BTreeMap;
use std::sync::Arc;

/// A fire is seen (its smoke, its light) within the first of the eye, and
/// gone beyond the second.
const FIRE_M: [f32; 2] = [350.0, 380.0];
/// The things on the ground, which are small. By then the stones and walls
/// round the place stand, and what would lie in one of them is left out.
const THINGS_M: [f32; 2] = [180.0, 230.0];

/// One place near the eye, as it is shown.
struct Shown {
    /// Who is home, as the host told it when this was made.
    home: Option<usize>,
    plan: Arc<Plan>,
    things: Things,
    fire: Option<Burning>,
}

/// What a place shows: whose sign, and what of it lies where.
struct Plan {
    at: [f32; 2],
    sign: Option<Sign>,
    laid: Vec<Lies>,
}

enum Things {
    Away,
    Coming(Job<EngineResult<Pieces<Stands>>>),
    Here(Pieces<Stands>),
}

/// What stands in the world.
#[derive(Default)]
struct Stands {
    lods: Vec<LodId>,
    solids: Vec<SolidsId>,
}

struct Burning {
    lamp: LampId,
    air: Vec<EmitterId>,
}

/// The one keeper of the signs in the drawn world.
pub struct HeldSigns {
    land: Arc<Continent>,
    /// By the place's number among the held ones.
    shown: BTreeMap<usize, Shown>,
}

impl HeldSigns {
    pub fn new(land: Arc<Continent>) -> Self {
        Self { land, shown: BTreeMap::new() }
    }

    /// Shows the places round `eye`; `host` says who is home and who lives.
    pub fn update(&mut self, world: &mut World, host: &Host, eye: Vec3) -> EngineResult<()> {
        let shows = |p: &solvane_areas::life::HeldPlace| p.who.iter().any(|h| h.sign.is_some());
        for (n, (place, home, lives)) in host.held_places().enumerate().filter(|(_, (p, ..))| shows(p)) {
            let far = solvane_base::flat::dist(eye, place.at);
            let gone = self.shown.get(&n).is_some_and(|s| s.home != home || far > FIRE_M[1]);
            if gone {
                self.shown.remove(&n).map_or(Ok(()), |s| s.take_down(world))?;
            }
            if far > FIRE_M[0] && !self.shown.contains_key(&n) {
                continue;
            }
            let shown = self.shown.entry(n).or_insert_with(|| {
                let (whose, left) = match home {
                    Some(i) => (Some(i), false),
                    None => (host.last_holder(place), true),
                };
                Shown { home, plan: Arc::new(plan(place, whose, left)), things: Things::Away, fire: None }
            });
            shown.burn(world, &self.land, home.is_some() && lives)?;
            shown.lay(world, &self.land, far)?;
        }
        Ok(())
    }
}

/// What lies at `place` when `whose` people are there, or have `left`.
fn plan(place: &solvane_areas::life::HeldPlace, whose: Option<usize>, left: bool) -> Plan {
    let who = whose.and_then(|i| place.who.get(i));
    let sign = who.and_then(|h| h.sign.clone());
    let laid = who.zip(sign.as_ref()).map_or(vec![], |(h, s)| {
        let mut all = s.laid(crate::life_camps::SEED, place.at, &h.stands);
        all.retain(|l| !left || s.things[l.thing].stays);
        all
    });
    Plan { at: place.at, sign, laid }
}

impl Shown {
    /// The fire burns while somebody lives who feeds it.
    fn burn(&mut self, world: &mut World, land: &Continent, burns: bool) -> EngineResult<()> {
        let fire = self.plan.sign.as_ref().and_then(|s| s.fire.as_ref()).filter(|_| burns);
        let Some(fire) = fire else {
            return self.fire.take().map_or(Ok(()), |f| f.put_out(world));
        };
        if self.fire.is_some() {
            return Ok(());
        }
        let sign = self.plan.sign.as_ref();
        let on = self.plan.laid.iter().find(|l| sign.is_some_and(|s| Some(&s.things[l.thing].prop) == fire.on.as_ref()));
        let [x, z] = on.map_or(self.plan.at, |l| l.at);
        let fire = CampFire {
            pos: Vec3::new(x, land.drawn_height(x, z) + fire.up_m, z),
            flames: fire.flames > 0.0,
            flame_scale: fire.flames,
            smoke_scale: fire.smoke,
            intensity: fire.light,
            range: fire.range_m,
            hue: match fire.burns {
                Burns::Warm => Hue::Warm,
                Burns::Cold => Hue::Cold,
                Burns::Venom => Hue::Venom,
                Burns::Rift => Hue::Rift,
            },
        };
        let mut air = vec![];
        if fire.flames {
            air.push(world.particles_mut().start(fire.flames())?);
            if fire.smoke_scale > 0.01 {
                air.push(world.particles_mut().start(smoke_over(&fire))?);
            }
        }
        self.fire = Some(Burning { lamp: world.add_lamp(fire.lamp())?, air });
        Ok(())
    }

    /// The things, made on a worker and put up a few a frame.
    fn lay(&mut self, world: &mut World, land: &Arc<Continent>, far: f32) -> EngineResult<()> {
        if far > THINGS_M[1] {
            return std::mem::replace(&mut self.things, Things::Away).take_down(world);
        }
        self.things = match std::mem::replace(&mut self.things, Things::Away) {
            Things::Away if far < THINGS_M[0] && !self.plan.laid.is_empty() => {
                let (land, plan) = (land.clone(), self.plan.clone());
                Things::Coming(Job::start("held place", move || made(&land, &plan))?)
            }
            Things::Coming(job) => match job.poll() {
                Some(made) => Things::Here(made.map_err(EngineError::InvalidValue)??),
                None => Things::Coming(job),
            },
            Things::Here(mut pieces) => {
                if !pieces.is_empty() {
                    if let Some(share) = Share::spare(world, "held place") {
                        pieces.some(world, &mut (), share)?;
                    }
                }
                Things::Here(pieces)
            }
            away => away,
        };
        Ok(())
    }

    fn take_down(mut self, world: &mut World) -> EngineResult<()> {
        self.fire.take().map_or(Ok(()), |f| f.put_out(world))?;
        self.things.take_down(world)
    }
}

impl Things {
    fn take_down(self, world: &mut World) -> EngineResult<()> {
        if let Things::Here(pieces) = self {
            for lod in pieces.made.lods {
                world.despawn_lod(lod);
            }
            for solids in pieces.made.solids {
                world.remove_solids(solids);
            }
        }
        Ok(())
    }
}

impl Burning {
    fn put_out(self, world: &mut World) -> EngineResult<()> {
        world.remove_lamp(self.lamp);
        for id in self.air {
            world.particles_mut().stop(id)?;
        }
        Ok(())
    }
}

/// How a thing lies on the ground at `at`: with its slope, unless `upright`.
fn lies(land: &Continent, l: &Lies, sink_m: f32, upright: bool) -> Place {
    let y = |x: f32, z: f32| land.drawn_height(x, z);
    let [x, z] = l.at;
    let place = Place::new(x, y(x, z) - sink_m * l.scale, z).with_scale(l.scale);
    if upright {
        return place.with_yaw_deg(l.yaw_deg);
    }
    let r = 0.8;
    let up = Vec3::new(y(x - r, z) - y(x + r, z), 2.0 * r, y(x, z - r) - y(x, z + r)).normalize();
    place.with_rotation(Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(l.yaw_deg.to_radians()))
}

/// Loads the props of a plan and cuts them into pieces. On a worker.
fn made(land: &Continent, plan: &Plan) -> EngineResult<Pieces<Stands>> {
    let mut coming = Pieces::new(Stands::default());
    let root = crate::pockets::props_dir();
    let things = plan.sign.iter().flat_map(|s| s.things.iter().enumerate());
    for (n, thing) in things {
        let places: Vec<Place> =
            plan.laid.iter().filter(|l| l.thing == n).map(|l| lies(land, l, thing.sink_m, thing.upright)).collect();
        if places.is_empty() {
            continue;
        }
        let (key, file) = prop_file(&thing.prop)
            .ok_or_else(|| EngineError::InvalidValue(format!("signs: there is no prop '{}'", thing.prop)))?;
        let parts = crate::pockets::load_scene_prop(&root.join(file), &root, key)?;
        let set = BTreeMap::from([(key, parts)]);
        let bodies = PropBodies::of_files(&[(key, file)], &set)?;
        let parts = set.into_values().next().unwrap_or_default();
        let vertices = parts.iter().map(|m| m.vertex_count()).sum();
        coming.put(vertices, move |world, _, out: &mut Stands| {
            let free: Vec<Place> = places.into_iter().filter(|p| !world.solid_blocks(p.position, 0.5)).collect();
            if free.is_empty() {
                return Ok(());
            }
            for part in parts {
                let lod = world.spawn_lod_prepared(vec![(part, THINGS_M[1])])?;
                out.lods.push(lod);
                for level in world.lod_levels(lod)? {
                    world.set_name(level, key);
                    world.set_passable(level, soft(key))?;
                }
                world.set_lod_places(lod, &free)?;
            }
            let solids = bodies.solids(key, &free);
            if !solids.is_empty() {
                out.solids.push(world.add_solids(solids)?);
            }
            Ok(())
        });
    }
    Ok(coming)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_thing_of_a_sign_has_its_prop_and_none_is_seen_to_change() {
        let signs = solvane_areas::life::signs::load(solvane_base::repo::data()).unwrap();
        assert!(!signs.is_empty());
        for (id, sign) in &signs {
            for t in &sign.things {
                assert!(prop_file(&t.prop).is_some(), "sign {id}: there is no prop {}", t.prop);
            }
        }
        assert!(FIRE_M[1] < solvane_rules::test_rules().ai.holders.change_m);
    }

    #[test]
    fn a_fire_goes_out_and_leaves_nothing_behind() {
        let mut world = World::new();
        let fire = CampFire { pos: Vec3::ZERO, flames: true, flame_scale: 0.7, smoke_scale: 0.8, intensity: 3.0, range: 11.0, hue: Hue::Warm };
        let air = vec![world.particles_mut().start(fire.flames()).unwrap()];
        Burning { lamp: world.add_lamp(fire.lamp()).unwrap(), air }.put_out(&mut world).unwrap();
        assert_eq!(world.lamps().count(), 0);
    }
}
