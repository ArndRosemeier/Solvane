//! Mutate only via Effects. A sleeping source owns no lamp or particle
//! slot. Existing particles finish their lives when the source stops.
use super::Moment;
use engine::prelude::*;

/// What light a drop in the air throws on in every direction: the sky's, and
/// the better half of the sun's or the moon's, from wherever one looks.
fn scattered(light: &engine::Light) -> f32 {
    light.ambient + 0.6 * (1. - light.ambient) * light.color.max_element()
}

/// When a source runs, asked of the world's clock, so that everyone in a
/// party sees the same whistle and the same geyser.
pub(super) type When = fn(Moment) -> bool;

#[derive(Default)]
pub(super) struct Effects {
    lights: Vec<Light>,
    sources: Vec<Source>,
}

/// A vaulted street can be shaded without being an enclosed Engine room.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Exposure {
    Open,
    Sheltered,
}

struct Light {
    exposure: Exposure,
    lamp: Lamp,
    room: Option<RoomId>,
    live: Option<LampId>,
}

struct Source {
    emitter: ParticleEmitter,
    reach: f32,
    /// Runs only while this says so (the whistle on the hour); None: always.
    when: Option<When>,
    /// Shines by the light that comes through it, as spray does against the
    /// sun: how white, by the light of the moment. None: as the emitter says.
    spray: Option<f32>,
    room: Option<RoomId>,
    live: Option<EmitterId>,
}

impl Effects {
    pub fn light(&mut self, world: &mut World, lamp: Lamp) -> EngineResult<()> {
        self.fixture(world, lamp, Exposure::Open)
    }

    pub(super) fn fixture(
        &mut self,
        world: &mut World,
        lamp: Lamp,
        exposure: Exposure,
    ) -> EngineResult<()> {
        let room = world.room_at(lamp.position);
        let mut light = Light {
            exposure,
            lamp,
            room,
            live: None,
        };
        light.update(world, 0., world.room_at(world.camera().eye()))?;
        self.lights.push(light);
        Ok(())
    }

    pub fn add(
        &mut self,
        world: &mut World,
        emitter: ParticleEmitter,
        reach: f32,
    ) -> EngineResult<()> {
        self.timed(world, emitter, reach, None, None)
    }

    pub fn timed(
        &mut self,
        world: &mut World,
        emitter: ParticleEmitter,
        reach: f32,
        when: Option<When>,
        spray: Option<f32>,
    ) -> EngineResult<()> {
        let room = world.room_at(emitter.position());
        let mut source = Source {
            emitter,
            room,
            reach,
            when,
            spray,
            live: None,
        };
        // A timed source waits for the first tick, which knows the time.
        if when.is_none() {
            source.update(world, Moment::default())?;
        }
        self.sources.push(source);
        Ok(())
    }

    pub fn tick(&mut self, world: &mut World, daylight: f32, now: Moment) -> EngineResult<()> {
        let inside = world.room_at(world.camera().eye());
        for light in &mut self.lights {
            light.update(world, daylight, inside)?;
        }
        for source in &mut self.sources {
            source.update(world, now)?;
        }
        Ok(())
    }

    pub fn remove(&mut self, world: &mut World) {
        for id in self.lights.drain(..).filter_map(|l| l.live) {
            world.remove_lamp(id);
        }
        for id in self.sources.drain(..).filter_map(|s| s.live) {
            let _ = world.particles_mut().stop(id);
        }
    }
}

impl Light {
    fn update(
        &mut self,
        world: &mut World,
        daylight: f32,
        inside: Option<RoomId>,
    ) -> EngineResult<()> {
        let mut lamp = self.lamp;
        let reach = if self.live.is_some() { 90. } else { 75. };
        let d = world.camera().eye().distance_squared(lamp.position);
        if self.room.is_none() && self.exposure == Exposure::Open {
            lamp.intensity *= (1. - daylight).clamp(0., 1.);
        }
        if d > reach * reach
            || lamp.intensity < 0.02
            || self.room.is_some_and(|r| !world.room_visible(r))
        {
            if let Some(id) = self.live.take() {
                world.remove_lamp(id);
            }
            return Ok(());
        }
        lamp.shadows &= d < 28. * 28. && self.room == inside;
        if let Some(id) = self.live {
            if world.lamp(id) != Some(&lamp) {
                world.set_lamp(id, lamp)?;
            }
        } else {
            let id = world.add_lamp(lamp)?;
            self.live = Some(id);
            world.set_lamp_room(id, self.room)?;
        }
        Ok(())
    }
}

impl Source {
    fn update(&mut self, world: &mut World, now: Moment) -> EngineResult<()> {
        let reach = self.reach + if self.live.is_some() { 20. } else { 0. };
        let awake = world
            .camera()
            .eye()
            .distance_squared(self.emitter.position())
            <= reach * reach
            && self.when.is_none_or(|w| w(now))
            && self.room.is_none_or(|r| world.room_visible(r));
        match (awake, self.live) {
            (true, None) => {
                let emitter = match self.spray {
                    Some(white) => self
                        .emitter
                        .with_emissive_intensity(white * scattered(world.light())),
                    None => self.emitter,
                };
                self.live = Some(world.particles_mut().start(emitter)?);
            }
            (false, Some(id)) => {
                world.particles_mut().stop(id)?;
                self.live = None;
            }
            _ => {}
        }
        Ok(())
    }
}

#[test]
fn lamps_and_fire_follow_the_camera_and_visible_rooms() {
    let mut world = World::new();
    let mut fx = Effects::default();
    let room = world
        .add_room(Room::new(Vec3::ZERO, Vec3::splat(3.)))
        .unwrap();
    let look = |w: &mut World, z| {
        w.look_orbit(Vec3::new(0., 0., z), 0., 1., 0.);
        w.update_room_visibility(1.);
    };
    look(&mut world, 0.);
    fx.light(&mut world, Lamp::fire(Vec3::ZERO)).unwrap();
    fx.light(&mut world, Lamp::fire(Vec3::X * 6.)).unwrap();
    fx.add(&mut world, ParticleEmitter::flames(Vec3::ZERO, 0.35), 70.)
        .unwrap();
    fx.tick(&mut world, 1., Moment::default()).unwrap();
    assert_eq!(world.lamps().count(), 1);
    assert!(world.lamps().next().unwrap().1.shadows);
    assert_eq!(world.particles_mut().running(), 1);
    look(&mut world, 12.);
    fx.tick(&mut world, 1., Moment::default()).unwrap();
    assert!(!world.room_visible(room));
    assert_eq!(world.lamps().count(), 0);
    assert_eq!(world.particles_mut().running(), 0);
    fx.tick(&mut world, 0., Moment::default()).unwrap();
    assert_eq!(world.lamps().count(), 1);
    look(&mut world, 200.);
    fx.tick(&mut world, 0., Moment::default()).unwrap();
    assert_eq!(world.lamps().count(), 0);
    look(&mut world, 0.);
    fx.tick(&mut world, 0., Moment::default()).unwrap();
    assert_eq!(world.particles_mut().running(), 1);
    fx.remove(&mut world);
    assert_eq!(world.particles_mut().running(), 0);
    assert_eq!(world.lamps().count(), 0);
}

#[test]
fn covered_street_lamps_keep_their_colour_by_day_and_sleep_at_a_distance() {
    let mut world = World::new();
    let mut fx = Effects::default();
    let lamp = Lamp::point(Vec3::ZERO, rgb(186, 121, 251), 4., 9.);
    world.look_orbit(Vec3::ZERO, 0., 1., 0.);
    fx.fixture(&mut world, lamp, Exposure::Sheltered).unwrap();
    fx.light(&mut world, Lamp::fire(Vec3::X)).unwrap();
    fx.tick(&mut world, 1., Moment::default()).unwrap();
    assert_eq!(world.lamps().count(), 1);
    assert_eq!(world.lamps().next().unwrap().1, &lamp);
    world.look_orbit(Vec3::Z * 180., 0., 1., 0.);
    fx.tick(&mut world, 1., Moment::default()).unwrap();
    assert_eq!(world.lamps().count(), 0);
    world.look_orbit(Vec3::ZERO, 0., 1., 0.);
    fx.tick(&mut world, 0., Moment::default()).unwrap();
    assert_eq!(world.lamps().count(), 2);
    fx.remove(&mut world);
    assert_eq!(world.lamps().count(), 0);
}

#[test]
fn a_timed_source_runs_only_in_its_time() {
    let mut world = World::new();
    let mut fx = Effects::default();
    world.look_orbit(Vec3::ZERO, 0., 1., 0.);
    let early: When = |now| now.hours.rem_euclid(1.) < 0.1;
    fx.timed(
        &mut world,
        ParticleEmitter::flames(Vec3::ZERO, 0.35),
        70.,
        Some(early),
        None,
    )
    .unwrap();
    assert_eq!(
        world.particles_mut().running(),
        0,
        "it waits to be told the time"
    );
    for (hours, running) in [(7.05, 1), (7.5, 0), (8., 1)] {
        fx.tick(
            &mut world,
            1.,
            Moment {
                hours,
                seconds: 0.,
                ..Moment::default()
            },
        )
        .unwrap();
        assert_eq!(world.particles_mut().running(), running, "at {hours}");
    }
}
