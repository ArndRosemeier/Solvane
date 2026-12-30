//! World events as a player sees and hears them. Everything here follows
//! from the host's state ([`crate::host::Host::events`], the same on every
//! seat) and the world clock, so a guest, a late one too, sees the star
//! fall at the moment the host does and nothing has to be told.
pub mod check;
pub mod chest;
mod crater;
mod falling;
#[cfg(test)]
mod faults;
mod herd;
mod moonflower;
mod ship;
pub mod shore;
mod stag;
mod tide;
mod whales;

use crate::host::Host;
use crate::livestock::Livestock;
use crate::sounds::{EventMoment, Sounds};
use engine::parallel::Job;
use engine::prelude::*;
use engine::minerals::{vein_material, VeinLook};
use falling::Falling;
use herd::Herds;
use moonflower::Moonflowers;
use solvane_areas::continent::Continent;
use solvane_base::crater::Crater;
use ship::Ships;
use solvane_rules::happenings::Kind;
use stag::Stags;
use std::sync::Arc;
use tide::Tides;
use whales::Whales;

/// A crater's stones and its star are there within this of the eye, and
/// go beyond the second.
const NEAR_M: f32 = 420.0;
const FAR_M: f32 = 520.0;
/// Sound travels this far in a second.
const SOUND_MPS: f32 = 343.0;
/// The light of a star in its crater, and how long it takes to die down
/// once its shell is open.
const GLOW: f32 = 1.5;
const COOLS_S: f32 = 6.0;
/// The colour of star metal's light.
const STARLIGHT: (u8, u8, u8) = (138, 190, 255);

/// Where to go, for the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventMark<'a> {
    pub at: [f32; 2],
    pub name: &'a str,
    pub about: &'a str,
}

/// The height of the sea without a wave in it. Whoever swims by an event's
/// clock lies in this: the live water ([`World::water_level_at`]) also holds
/// the ripples a body has just stirred up itself, and they threw the whales up
/// and down five times a second.
fn still_sea(world: &World, land: &Continent) -> f32 {
    land.map.frame.sea_level_m + world.tide()
}

/// The event's mark on the map: from the moment it arrives until there is
/// nothing left to find, or to see.
pub fn mark(host: &Host) -> Option<EventMark<'_>> {
    let now = host.events().now.as_ref().filter(|n| n.kind == Kind::WhiteStag).or(host.event_arrived())?;
    let kind = &host.rules().events.kinds[&now.kind];
    let at = match now.kind {
        // It is marked where it is just now.
        Kind::Migration => host.herd()?.middle(host.clock_s()),
        Kind::WhalePassage => host.pod()?.middle(host.clock_s()),
        Kind::MerchantShip => [now.at[0], now.at[2]],
        // The hoard is not told: whoever follows finds it.
        Kind::WhiteStag if host.event_arrived().is_none() => host.stag()?.0,
        _ => host.cache_pile(&now.id()).map(|_| [now.at[0], now.at[2]])?,
    };
    Some(EventMark { at, name: &kind.name, about: &kind.about })
}

/// The craters `host` remembers, into the land: before it is streamed.
pub fn lay_craters(continent: &Continent, host: &Host) -> EngineResult<()> {
    for crater in &host.events().craters {
        continent.craters().add(*crater).map_err(EngineError::InvalidValue)?;
    }
    Ok(())
}

/// A crater as it is drawn.
struct Shown {
    crater: Crater,
    building: Option<Job<EngineResult<crater::Made>>>,
    /// Its floor under the middle, once it is built.
    foot: Vec3,
    entities: Vec<EntityId>,
    glow: Option<CustomMaterialId>,
    lamp: Option<LampId>,
    /// Its smoke and its embers.
    air: Vec<EmitterId>,
    /// 1 while the star burns, 0 when it is cold.
    lit: f32,
}

/// The one keeper of what events add to the drawn world.
pub struct EventShow {
    continent: Arc<Continent>,
    /// The craters the streamed land was made with or has been told of.
    told: Vec<Crater>,
    shown: Vec<Shown>,
    /// Glows of craters that were taken down, for the next ones: a material
    /// stays in the world once it is added, and there is room for 512.
    spent: Vec<CustomMaterialId>,
    falling: Option<Falling>,
    /// The boom on its way to the ear: when it is heard, and from where.
    boom: Option<(f64, Vec3)>,
    tides: Tides,
    herds: Herds,
    flowers: Moonflowers,
    stags: Stags,
    whales: Whales,
    ships: Ships,
}

impl EventShow {
    pub fn new(continent: Arc<Continent>) -> Self {
        let told = continent.craters().iter().copied().collect();
        Self {
            continent,
            told,
            shown: vec![],
            spent: vec![],
            falling: None,
            boom: None,
            tides: Tides::default(),
            herds: Herds::default(),
            flowers: Moonflowers::default(),
            stags: Stags::default(),
            whales: Whales::default(),
            ships: Ships::default(),
        }
    }

    /// Once a frame. `animals` are the towns', whose kinds a great herd is of.
    pub fn update(
        &mut self,
        world: &mut World,
        host: &Host,
        animals: Option<&Livestock>,
        sounds: &mut Sounds,
        clock_s: f64,
        dt: f32,
    ) -> EngineResult<()> {
        let eye = world.camera().eye();
        self.tell_the_land(world, host)?;
        self.fall(world, host, sounds, clock_s, eye)?;
        self.tides.update(world, host, sounds, &self.continent, clock_s, dt)?;
        self.herds.update(world, host, sounds, &self.continent, animals, clock_s, dt)?;
        self.stags.update(world, host, sounds, &self.continent, clock_s, dt)?;
        self.whales.update(world, host, sounds, &self.continent, clock_s, dt)?;
        self.ships.update(world, host, sounds, &self.continent, clock_s, dt)?;
        self.flowers.update(world, host, sounds, &self.continent, clock_s, dt)?;
        self.craters(world, host, eye, dt)
    }

    /// A new crater is part of the land from now on.
    fn tell_the_land(&mut self, world: &mut World, host: &Host) -> EngineResult<()> {
        lay_craters(&self.continent, host)?;
        for crater in &host.events().craters {
            if self.told.contains(crater) {
                continue;
            }
            let [low, high] = crater.bounds();
            world.refresh_land(low, high);
            self.told.push(*crater);
        }
        Ok(())
    }

    fn fall(
        &mut self,
        world: &mut World,
        host: &Host,
        sounds: &mut Sounds,
        clock_s: f64,
        eye: Vec3,
    ) -> EngineResult<()> {
        let star = &host.rules().events.star;
        let seen = host.events().now.as_ref().and_then(|now| Some((now, falling::seen_for(now, star, clock_s)?)));
        if let Some((now, since)) = seen {
            if self.falling.as_ref().is_none_or(|f| f.id != now.id()) {
                if let Some(old) = self.falling.take() {
                    old.end(world)?;
                }
                let falling = Falling::new(now, star);
                if since < 1.0 {
                    sounds.event(world, EventMoment::StarFalls, eye, falling.at(0.3))?;
                }
                self.falling = Some(falling);
            }
        } else if let Some(old) = self.falling.take() {
            old.end(world)?;
        }
        if let (Some(f), Some((_, since))) = (&mut self.falling, seen) {
            if f.update(world, since as f32)? {
                let heard = clock_s + f64::from(eye.distance(f.ground) / SOUND_MPS);
                self.boom = Some((heard, f.ground));
            }
        }
        if let Some((_, from)) = self.boom.take_if(|(at, _)| clock_s >= *at) {
            sounds.event(world, EventMoment::StarLands, eye, from)?;
        }
        Ok(())
    }

    fn craters(&mut self, world: &mut World, host: &Host, eye: Vec3, dt: f32) -> EngineResult<()> {
        let far = |c: &Crater| solvane_base::flat::dist(eye, c.at);
        for crater in &host.events().craters {
            if far(crater) < NEAR_M && self.shown.iter().all(|s| s.crater != *crater) {
                let (land, crater) = (self.continent.clone(), *crater);
                self.shown.push(Shown {
                    crater,
                    building: Some(Job::start("crater", move || crater::build(&land, &crater))?),
                    foot: Vec3::ZERO,
                    entities: vec![],
                    glow: None,
                    lamp: None,
                    air: vec![],
                    lit: 0.0,
                });
            }
        }
        // The star still burns while its shell is shut.
        let burns = host.event_arrived().and_then(|now| {
            host.cache_pile(&now.id())?;
            now.crater(&host.rules().events.star)
        });
        let mut kept = vec![];
        for mut s in std::mem::take(&mut self.shown) {
            if far(&s.crater) > FAR_M || !host.events().craters.contains(&s.crater) {
                self.spent.extend(s.take_down(world)?);
                continue;
            }
            s.finish(world, burns == Some(s.crater), &mut self.spent)?;
            s.burn(world, burns == Some(s.crater), dt)?;
            kept.push(s);
        }
        self.shown = kept;
        Ok(())
    }
}

impl Shown {
    /// Put up what the worker has built.
    fn finish(&mut self, world: &mut World, burns: bool, spent: &mut Vec<CustomMaterialId>) -> EngineResult<()> {
        let Some(made) = self.building.as_ref().and_then(Job::poll) else {
            return Ok(());
        };
        self.building = None;
        let made = made.map_err(EngineError::InvalidValue)??;
        let glow = match spent.pop() {
            Some(glow) => glow,
            None => {
                let look = VeinLook { glow: 0.0, pulse_speed: 0.5, pulse_every_m: 6.0, ..Default::default() };
                world.add_material(vein_material(&look))?
            }
        };
        self.foot = made.foot;
        let place = Place::new(made.foot.x, made.foot.y, made.foot.z);
        for (mesh, solid, glows) in made.parts {
            let id = world.place_prepared(mesh, place)?;
            if solid {
                world.add_body(id, Body::fixed().shape(BodyShape::Mesh))?;
            }
            if glows {
                world.set_custom_material(id, glow)?;
            }
            self.entities.push(id);
        }
        self.glow = Some(glow);
        self.lit = if burns { 1.0 } else { 0.0 };
        Ok(())
    }

    /// The star's light, its lamp and the thread of smoke over it.
    fn burn(&mut self, world: &mut World, burns: bool, dt: f32) -> EngineResult<()> {
        let Some(glow) = self.glow else {
            return Ok(());
        };
        self.lit = if burns { 1.0 } else { (self.lit - dt / COOLS_S).max(0.0) };
        world.set_material_param(glow, 0, [GLOW * self.lit, 0.5, 6.0, 0.0])?;
        if self.lit <= 0.0 {
            return self.put_out(world);
        }
        let (r, g, b) = STARLIGHT;
        let at = self.foot + Vec3::Y * 3.0;
        let lamp = Lamp::point(at, rgb(r, g, b), 16.0 * self.lit, self.crater.radius_m * 3.4).flicker(0.12);
        match self.lamp {
            Some(id) => world.set_lamp(id, lamp)?,
            None => {
                self.lamp = Some(world.add_lamp(lamp)?);
                for air in [crater::smoke(self.foot), crater::embers(self.foot, &self.crater)] {
                    self.air.push(world.particles_mut().start(air)?);
                }
            }
        }
        Ok(())
    }

    fn put_out(&mut self, world: &mut World) -> EngineResult<()> {
        if let Some(lamp) = self.lamp.take() {
            world.remove_lamp(lamp);
        }
        for id in self.air.drain(..) {
            world.particles_mut().stop(id)?;
        }
        Ok(())
    }

    /// Out of the world. Gives back its glow, for another crater.
    fn take_down(mut self, world: &mut World) -> EngineResult<Option<CustomMaterialId>> {
        self.put_out(world)?;
        for id in self.entities.drain(..) {
            world.despawn(id);
        }
        Ok(self.glow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn craters_that_come_and_go_share_one_glow() {
        let mut world = World::new();
        let mut spent = vec![];
        for n in 0..5u32 {
            let made = || Ok(crater::Made { foot: Vec3::ZERO, parts: vec![] });
            let mut shown = Shown {
                crater: Crater { at: [n as f32, 0.0], radius_m: 5.0, depth_m: 1.0, seed: n },
                building: Some(Job::start("crater", made).unwrap()),
                foot: Vec3::ZERO,
                entities: vec![],
                glow: None,
                lamp: None,
                air: vec![],
                lit: 0.0,
            };
            while shown.glow.is_none() {
                shown.finish(&mut world, true, &mut spent).unwrap();
            }
            shown.burn(&mut world, true, 0.1).unwrap();
            spent.extend(shown.take_down(&mut world).unwrap());
        }
        assert_eq!((world.custom_material_count(), spent.len()), (1, 1));
    }
}
