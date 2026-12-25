//! Active volcanoes, as a player sees and hears them: lava that runs down the
//! flanks, a plume, a fountain, bombs, and an eruption every few minutes.
//! The land under it is `solvane_areas::continent::volcano`. All of it moves
//! by the world's clock, so nothing has to be told to a party.
mod blocks;
mod fire;
mod plume;
mod sheet;

use crate::sounds::{EventMoment, Sounds};
use engine::parallel::Job;
use engine::prelude::*;
use fire::Fire;
use plume::Plume;
use sheet::Sheet;
pub(crate) use sheet::{put, quads, Stream};
use solvane_areas::continent::{volcano::Volcano, Continent};
use solvane_base::flat;
use std::sync::Arc;

/// A volcano is there within this of the eye, and goes beyond the second.
const NEAR_M: f32 = 3900.0;
const FAR_M: f32 = 4300.0;
/// Bombs are heard this far, and sound takes its time.
const HEARD_M: f32 = 1300.0;
const SOUND_MPS: f32 = 343.0;
/// A lamp every so many points of a flow, for the nearest few.
const LAMP_EVERY: usize = 5;
const LAMPS: usize = 14;
/// One of these lights the flank round it.
const WIDE_EVERY: usize = 9;
const LAVA_SOUND_EVERY: usize = 11;
const LAMPS_M: f32 = 190.0;
/// How brightly the cracks shine, and how wide a plate of crust is.
const GLOW: f32 = 6.0;
const PLATE_M: f32 = 2.1;
const LAKE_PLATE_M: f32 = 7.0;

/// The lava's surface: small plates on the flows, great ones on a lake.
fn skins() -> [CustomMaterial; 2] {
    [
        ("lava flow", PLATE_M, 0.0),
        ("lava lake", LAKE_PLATE_M, 1.0),
    ]
    .map(|(name, plate, lake)| skin(name, GLOW, [plate, lake, 0.0]))
}

/// The skin of lava that runs (or lies in a `lake`, 1), in plates of crust
/// `plate` metres across, with so much of it `open` between them (0..1): the
/// one way lava looks, wherever it is. `glow` is how brightly it shines.
pub(crate) fn skin(name: &str, glow: f32, [plate, lake, open]: [f32; 3]) -> CustomMaterial {
    CustomMaterial::new(name, include_str!("volcano/lava.wgsl")).param(0, [glow, plate, lake, open])
}

/// The one keeper of what volcanoes add to the drawn world.
pub struct VolcanoShow {
    continent: Arc<Continent>,
    skins: Option<[CustomMaterialId; 2]>,
    shown: Vec<Shown>,
    /// Those whose crater and lava have their steady sounds.
    heard: Vec<usize>,
}

struct Shown {
    /// Which of the continent's.
    index: usize,
    building: Option<Job<EngineResult<[Vec<Sheet>; 2]>>>,
    /// Each with its place and how far it is lifted off it.
    sheets: Vec<(EntityId, Vec3, f32)>,
    blocks: Vec<EntityId>,
    plume: Option<Plume>,
    fire: Fire,
    lamps: Vec<LampId>,
    /// The last throw that was heard coming, and the booms on their way.
    slot: i64,
    booms: Vec<(f64, f32)>,
    erupting: bool,
}

impl VolcanoShow {
    pub fn new(continent: Arc<Continent>) -> Self {
        Self {
            continent,
            skins: None,
            shown: vec![],
            heard: vec![],
        }
    }

    /// Once a frame.
    pub fn update(
        &mut self,
        world: &mut World,
        sounds: Option<&mut Sounds>,
        clock_s: f64,
    ) -> EngineResult<()> {
        let eye = world.camera().eye();
        for (index, v) in self.continent.volcanoes().iter().enumerate() {
            if flat::dist(eye, v.spec.at) < NEAR_M && self.shown.iter().all(|s| s.index != index) {
                self.shown
                    .push(Shown::start(&self.continent, index, clock_s)?);
            }
        }
        let mut sounds = sounds;
        let mut kept = vec![];
        for mut s in std::mem::take(&mut self.shown) {
            let v = &self.continent.volcanoes()[s.index];
            if flat::dist(eye, v.spec.at) > FAR_M {
                s.end(world)?;
                continue;
            }
            s.finish(world, v, &mut self.skins)?;
            if s.plume.is_some() {
                s.live(world, v, eye, clock_s)?;
                if let Some(sounds) = &mut sounds {
                    s.sound(world, sounds, v, eye, clock_s)?;
                    if !self.heard.contains(&s.index) {
                        self.heard.push(s.index);
                        steady_sounds(sounds, v);
                    }
                }
            }
            kept.push(s);
        }
        self.shown = kept;
        Ok(())
    }

    /// Nothing more is being made (for a scene that is to be shot).
    pub fn ready(&self) -> bool {
        self.shown.iter().all(|s| s.plume.is_some())
    }
}

/// The crater's rumble, and the lava's own along every flow.
fn steady_sounds(sounds: &mut Sounds, v: &Volcano) {
    let [x, z] = v.spec.at;
    sounds.add_emitter("volcano", Vec3::new(x, v.spec.lake.y_m, z));
    for p in v
        .flows
        .iter()
        .flat_map(|f| f.points.iter().step_by(LAVA_SOUND_EVERY))
    {
        sounds.add_emitter("lava", Vec3::new(p.at[0], p.y, p.at[1]));
    }
}

impl Shown {
    fn start(continent: &Arc<Continent>, index: usize, clock_s: f64) -> EngineResult<Self> {
        let land = continent.clone();
        let building = Job::start("volcano", move || {
            for skin in skins() {
                skin.check()?;
            }
            let v = &land.volcanoes()[index];
            Ok([sheet::prepare(v)?, blocks::prepare(&land, v)?])
        })?;
        Ok(Self {
            index,
            building: Some(building),
            sheets: vec![],
            blocks: vec![],
            plume: None,
            fire: Fire::new(),
            lamps: vec![],
            slot: fire::slot(clock_s),
            booms: vec![],
            erupting: false,
        })
    }

    /// Put up what the worker has built. The first sheet is the lake.
    fn finish(
        &mut self,
        world: &mut World,
        v: &Volcano,
        ids: &mut Option<[CustomMaterialId; 2]>,
    ) -> EngineResult<()> {
        let Some(made) = self.building.as_ref().and_then(Job::poll) else {
            return Ok(());
        };
        self.building = None;
        let [flow, lake] = match *ids {
            Some(ids) => ids,
            None => {
                let [flow, lake] = skins();
                *ids.insert([world.add_material(flow)?, world.add_material(lake)?])
            }
        };
        let [sheets, blocks] = made.map_err(EngineError::InvalidValue)??;
        for b in blocks {
            let id = world.place_prepared(b.mesh, Place::new(b.at.x, b.at.y, b.at.z))?;
            world.add_body(id, Body::fixed().shape(BodyShape::Mesh))?;
            self.blocks.push(id);
        }
        for (k, s) in sheets.into_iter().enumerate() {
            let id = world.place_prepared(s.mesh, Place::new(s.at.x, s.at.y, s.at.z))?;
            world.set_custom_material(id, if k == 0 { lake } else { flow })?;
            self.sheets.push((id, s.at, 0.0));
        }
        self.plume = Some(Plume::new(world, v)?);
        Ok(())
    }

    fn live(
        &mut self,
        world: &mut World,
        v: &Volcano,
        eye: Vec3,
        clock_s: f64,
    ) -> EngineResult<()> {
        // Far land is drawn from fewer points, which would swallow the
        // channels: the sheets rise a little with the distance.
        for (id, at, lifted) in &mut self.sheets {
            let lift = ((eye.distance(*at) - 150.0) * 0.0075).clamp(0.0, 7.0);
            if (lift - *lifted).abs() > 0.04 {
                *lifted = lift;
                world.set_place(*id, Place::new(at.x, at.y + lift, at.z))?;
            }
        }
        if let Some(plume) = &mut self.plume {
            plume.update(world, v, fire::fury(&v.spec.erupts, clock_s))?;
        }
        self.fire.update(world, v, clock_s)?;
        self.light(world, v, eye)
    }

    /// The lava lights what stands beside it, near the eye.
    fn light(&mut self, world: &mut World, v: &Volcano, eye: Vec3) -> EngineResult<()> {
        let red = rgb(255, 96, 28);
        let lamps = |every: usize, up: f32| {
            (v.flows
                .iter()
                .flat_map(move |f| f.points.iter().step_by(every)))
            .map(move |p| (Vec3::new(p.at[0], p.y + up, p.at[1]), p.half_m * p.heat))
        };
        let mut near: Vec<(f32, Vec3, f32)> = lamps(LAMP_EVERY, 2.2)
            .map(|(at, size)| (at.distance(eye), at, size))
            .filter(|(d, ..)| *d < LAMPS_M)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(LAMPS);
        let close = near.iter().map(|&(d, at, size)| {
            let fade = 1.0 - solvane_base::ease::smoothstep(LAMPS_M * 0.7, LAMPS_M, d);
            Lamp::point(at, red, 8.0 * size * fade, 38.0).flicker(0.08)
        });
        // Strong ones redden the whole flank, from however far one looks. They hang
        // low: higher up each shows as a ball of light in the haze.
        let wide = lamps(WIDE_EVERY, 5.0).map(|(at, size)| Lamp::point(at, red, 30.0 * size, 90.0));
        let lit: Vec<Lamp> = close.chain(wide).collect();
        for (k, &lamp) in lit.iter().enumerate() {
            match self.lamps.get(k) {
                Some(&id) => world.set_lamp(id, lamp)?,
                None => self.lamps.push(world.add_lamp(lamp)?),
            }
        }
        for id in self.lamps.drain(lit.len().min(self.lamps.len())..) {
            world.remove_lamp(id);
        }
        Ok(())
    }

    /// A boom for every throw, later the farther away one stands.
    fn sound(
        &mut self,
        world: &mut World,
        sounds: &mut Sounds,
        v: &Volcano,
        eye: Vec3,
        clock_s: f64,
    ) -> EngineResult<()> {
        let at = Vec3::new(v.spec.at[0], v.spec.lake.y_m, v.spec.at[1]);
        let far = eye.distance(at);
        let erupting = fire::fury(&v.spec.erupts, clock_s) > 0.0;
        if erupting && !self.erupting && far < HEARD_M * 2.0 {
            sounds.event(world, EventMoment::VolcanoErupts, eye, at)?;
        }
        self.erupting = erupting;
        let slot = fire::slot(clock_s);
        if slot != self.slot {
            self.slot = slot;
            let hard = fire::throw(&v.spec.erupts, slot);
            if hard > 0.0 && far < HEARD_M {
                self.booms
                    .push((clock_s + f64::from(far / SOUND_MPS), hard));
            }
        }
        let due = self.booms.iter().filter(|(at, _)| clock_s >= *at).count();
        for _ in self.booms.drain(..due) {
            sounds.event(world, EventMoment::VolcanoThrows, eye, at)?;
        }
        Ok(())
    }

    fn end(self, world: &mut World) -> EngineResult<()> {
        for id in self.sheets.into_iter().map(|s| s.0).chain(self.blocks) {
            world.despawn(id);
        }
        for id in self.lamps {
            world.remove_lamp(id);
        }
        if let Some(plume) = self.plume {
            plume.end(world);
        }
        self.fire.end(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lavas_skin_is_a_valid_material() {
        skins()[0].check().unwrap();
    }

    /// The lava keeps clear of the ground it runs over (it meets it at its
    /// banks alone), and the blocks beside it lie on theirs.
    #[test]
    #[ignore = "slow: shapes the whole continent"]
    fn no_lava_and_no_block_of_it_flickers() -> EngineResult<()> {
        const CLEAR_M: f32 = 0.05;
        let area = crate::land::game_area()?;
        let land = crate::land::game_continent(&solvane_base::repo::data(), area, 8.0)?;
        let mut faults = 0;
        for v in land.volcanoes() {
            let id = &v.spec.id;
            let (mut all, mut near) = (0, 0);
            for s in sheet::prepare(v)? {
                for p in &s.mesh.built().positions {
                    let p = s.at + *p;
                    let gap = p.y - land.drawn_height(p.x, p.z);
                    all += 1;
                    near += usize::from(gap.abs() < CLEAR_M);
                }
            }
            println!(
                "{id}: {near} of {all} points of the lava lie within {CLEAR_M} m of the ground"
            );
            faults += usize::from(near * 20 > all);
            let mut world = World::new();
            for b in blocks::prepare(&land, v)? {
                world.place_prepared(b.mesh, Place::new(b.at.x, b.at.y, b.at.z))?;
            }
            let ground = |p: Vec3| {
                let lava = land.lava_at(p.x, p.z).unwrap_or(f32::MIN);
                p.y <= land.drawn_height(p.x, p.z).max(lava)
            };
            faults += crate::faults::count(id, &world, &ground);
        }
        assert_eq!(faults, 0, "faults printed above");
        Ok(())
    }
}
