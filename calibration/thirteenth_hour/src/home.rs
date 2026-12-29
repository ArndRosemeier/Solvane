//! What Ada's room is to the eye: its floors on all six sides, the windows in
//! their curves, the glass and brass body seen from outside, the way in, and
//! everything she owns. Where her things stand is in `data/looks/ada_room.json`.
//! Everything is made on a worker (`prepare`), comes in a few pieces a frame
//! and is hidden from whoever is far off.
use engine::prelude::*;
use std::collections::VecDeque;
use std::path::Path;

mod clutter;
mod furnish;
mod heap;
mod instruments;
mod kit;
mod makings;
mod shell;
mod windows;

/// Whoever is farther off than this sees the body of the room, not its inside.
const INDOORS_M: f32 = 70.;
/// Its many small lamps burn only for those in it or at its windows.
const LAMPS_M: f32 = 34.;
/// How bright the small sun in its middle is.
const SUN: f32 = 40.;

pub(crate) fn brass() -> Color {
    rgb(222, 172, 92)
}

/// Where the files of the room lie.
#[derive(Clone, Copy)]
pub struct Files<'a> {
    /// `game/assets`.
    pub assets: &'a Path,
    /// `calibration/assets/textures`.
    pub textures: &'a Path,
    /// `data/looks/ada_room.json`.
    pub list: &'a Path,
}

/// What a piece is made of, as the world must be told.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Make {
    Plain,
    Clear,
    Stained,
}

pub(crate) struct Piece {
    pub mesh: PreparedMesh,
    pub at: Place,
    pub make: Make,
    /// Seen only by those near enough to look in.
    pub indoors: bool,
}

/// A flame or a lamp: where, how bright at 1 m and how far it reaches.
#[derive(Clone, Copy)]
pub(crate) struct Light {
    pub at: Vec3,
    pub bright: f32,
    pub reach: f32,
    pub color: Color,
}

#[derive(Default)]
pub(crate) struct Made {
    pub pieces: Vec<Piece>,
    pub solids: Vec<(Place, Vec3)>,
    pub lights: Vec<Light>,
    /// Plants by their levels of detail, each with its places.
    pub plants: Vec<(Vec<(PreparedMesh, f32)>, Vec<Place>)>,
    pub fires: Vec<(Vec3, Vec3)>,
    /// Lit panes for those too far off to see the room behind them.
    pub afar: Mesh,
}

impl Made {
    pub fn add(&mut self, mesh: Mesh, at: Place, make: Make, indoors: bool) {
        if mesh.face_count() > 0 {
            let mesh = mesh.prepare();
            self.pieces.push(Piece { mesh, at, make, indoors });
        }
    }
}

/// The whole room. Mutated only by `enter`, `step` and `leave`.
pub struct Home {
    middle: Vec3,
    ready: VecDeque<Piece>,
    plants: Vec<(Vec<(PreparedMesh, f32)>, Vec<Place>)>,
    solids: Vec<(Place, Vec3)>,
    lights: Vec<Light>,
    fires: Vec<(Vec3, Vec3)>,
    sun: Option<[PreparedMesh; 2]>,
    afar: Option<PreparedMesh>,
    evening: Option<EntityId>,
    sunlight: Option<LampId>,
    glass: [Option<CustomMaterialId>; 2],
    ids: Vec<EntityId>,
    indoors: Vec<EntityId>,
    woods: Vec<LodId>,
    boxes: Vec<ColliderBox>,
    turning: Vec<EntityId>,
    lamps: Vec<LampId>,
    burning: Vec<EmitterId>,
    seen: bool,
}

impl Home {
    /// `middle` is the room's middle in the world.
    pub fn prepare(files: Files<'_>, middle: Vec3) -> EngineResult<Self> {
        let mut made = made(files)?;
        for piece in &mut made.pieces {
            piece.at.position += middle;
        }
        for (at, _) in &mut made.solids {
            at.position += middle;
        }
        for light in &mut made.lights {
            light.at += middle;
        }
        for place in made.plants.iter_mut().flat_map(|p| &mut p.1) {
            place.position += middle;
        }
        for fire in &mut made.fires {
            fire.0 += middle;
        }
        Ok(Self {
            middle,
            ready: made.pieces.into(),
            plants: made.plants,
            solids: made.solids,
            lights: made.lights,
            fires: made.fires,
            sun: Some(makings::sun()?),
            afar: Some(made.afar.prepare()),
            evening: None,
            sunlight: None,
            glass: [None; 2],
            ids: vec![],
            indoors: vec![],
            woods: vec![],
            boxes: vec![],
            turning: vec![],
            lamps: vec![],
            burning: vec![],
            seen: true,
        })
    }

    /// Some of it; true once all of it is there.
    pub fn enter(&mut self, world: &mut World, some: usize) -> EngineResult<bool> {
        for (at, half) in self.solids.drain(..) {
            self.boxes.push(world.add_collider_box(at, half)?);
        }
        if let Some(sun) = self.sun.take() {
            for mesh in sun {
                let id = world.place_prepared(mesh, at(self.middle))?;
                world.set_casts_shadow(id, false)?;
                world.set_passable(id, true)?;
                self.turning.push(id);
            }
        }
        if let Some(panes) = self.afar.take() {
            let id = world.place_prepared(panes, at(self.middle))?;
            world.set_exterior(id, true)?;
            world.set_casts_shadow(id, false)?;
            world.set_passable(id, true)?;
            world.set_unseen(id, self.seen)?;
            self.evening = Some(id);
        }
        for _ in 0..some {
            let Some(piece) = self.ready.pop_front() else {
                let Some((levels, places)) = self.plants.pop() else { return Ok(true) };
                let id = world.spawn_lod_prepared(levels)?;
                self.woods.push(id);
                world.set_lod_places(id, &places)?;
                continue;
            };
            let id = world.place_prepared(piece.mesh, piece.at)?;
            self.ids.push(id);
            world.set_exterior(id, true)?;
            if piece.make != Make::Plain {
                let glass = self.glass(world, piece.make)?;
                world.set_custom_material(id, glass)?;
                world.set_casts_shadow(id, false)?;
            }
            if piece.indoors {
                self.indoors.push(id);
                // What one walks on and into has bodies of its own.
                world.set_passable(id, true)?;
            }
        }
        Ok(self.ready.is_empty() && self.plants.is_empty())
    }

    fn glass(&mut self, world: &mut World, make: Make) -> EngineResult<CustomMaterialId> {
        let k = usize::from(make == Make::Stained);
        if self.glass[k].is_none() {
            self.glass[k] = Some(world.add_material(if k == 1 {
                engine_canopy::stained_glass()
            } else {
                engine_canopy::glass()
            })?);
        }
        Ok(self.glass[k].expect("made above"))
    }

    /// A frame: the small sun turns, and nothing burns or shows for nobody.
    pub fn step(&mut self, world: &mut World, seconds: f64, eye: Vec3) -> EngineResult<()> {
        let far = eye.distance(self.middle);
        let seen = far < INDOORS_M;
        if seen != self.seen {
            self.seen = seen;
            for &id in self.indoors.iter().chain(&self.turning) {
                world.set_unseen(id, !seen)?;
            }
            if let Some(id) = self.evening {
                world.set_unseen(id, seen)?;
            }
        }
        // The sun in the middle lights every floor from above, as a sun does,
        // and the windows for whoever is outside.
        if seen && self.sunlight.is_none() {
            let sun = Lamp::point(self.middle, rgb(255, 222, 178), SUN, 19.).shadows(true);
            self.sunlight = Some(world.add_lamp(sun)?);
        } else if !seen {
            if let Some(id) = self.sunlight.take() {
                world.remove_lamp(id);
            }
        }
        if (far < LAMPS_M) != !self.lamps.is_empty() {
            self.light(world, far < LAMPS_M)?;
        }
        if seen {
            let turn = |rate: f64| (seconds * rate).rem_euclid(360.) as f32;
            for (id, spin) in self.turning.iter().zip([
                Quat::from_rotation_y(turn(4.).to_radians()),
                Quat::from_rotation_x(turn(-6.5).to_radians()) * Quat::from_rotation_z(0.4),
            ]) {
                world.set_place(*id, at(self.middle).with_rotation(spin))?;
            }
        }
        Ok(())
    }

    fn light(&mut self, world: &mut World, on: bool) -> EngineResult<()> {
        if !on {
            self.dark(world);
            return Ok(());
        }
        for l in &self.lights {
            let lamp = Lamp::point(l.at, l.color, l.bright, l.reach).flicker(0.05);
            self.lamps.push(world.add_lamp(lamp)?);
        }
        for &(at, up) in &self.fires {
            let fire = ParticleEmitter::flames(at, 0.42)
                .with_velocity(up * 0.75)
                .with_acceleration(up * 0.5);
            self.burning.push(world.particles_mut().start(fire)?);
        }
        Ok(())
    }

    fn dark(&mut self, world: &mut World) {
        for id in self.lamps.drain(..) {
            world.remove_lamp(id);
        }
        world.particles_mut().stop_all(&self.burning);
        self.burning.clear();
    }

    pub fn leave(&mut self, world: &mut World) {
        self.dark(world);
        if let Some(id) = self.sunlight.take() {
            world.remove_lamp(id);
        }
        self.ready.clear();
        self.plants.clear();
        self.indoors.clear();
        for id in self.ids.drain(..).chain(self.turning.drain(..)).chain(self.evening.take()) {
            world.despawn(id);
        }
        for id in self.woods.drain(..) {
            world.despawn_lod(id);
        }
        for id in self.boxes.drain(..) {
            world.remove_collider_box(id);
        }
    }
}

/// All of it, in metres from the room's middle.
fn made(files: Files<'_>) -> EngineResult<Made> {
    let mut made = Made::default();
    shell::build(files, &mut made)?;
    furnish::build(files, &mut made)?;
    Ok(made)
}

pub(crate) fn at(p: Vec3) -> Place {
    Place::new(p.x, p.y, p.z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::room;
    use crate::tour::{tests::Walk, Tour};

    /// With all of it in the way one still gets round, nothing she made is
    /// inside out, and it all stands in the room.
    #[test]
    #[ignore = "slow: loads every model and picture of the room"]
    fn a_walk_past_all_she_owns() -> EngineResult<()> {
        let repo = solvane_base::repo::root();
        let made = made(Files {
            assets: &repo.join("game/assets"),
            textures: &repo.join("calibration/assets/textures"),
            list: &repo.join("data/looks/ada_room.json"),
        })?;
        let mut points = 0;
        for (i, piece) in made.pieces.iter().enumerate() {
            points += piece.mesh.vertex_count();
            let wrong = engine::inside_out::find(piece.mesh.built());
            let one = wrong.first().map(|s| s.centre());
            assert!(piece.make != Make::Plain || wrong.is_empty(), "piece {i} at {:?}: {} from {one:?}", piece.at, wrong.len());
        }
        // TMP
        for p in made.pieces.iter().filter(|p| p.mesh.vertex_count() > 15000) {
            let b = p.mesh.built(); let (lo, hi) = b.positions.iter().fold((Vec3::MAX, Vec3::MIN), |(a, c), p| (a.min(*p), c.max(*p)));
            println!("{} {:?} {:?} e{:.1} m{:.1} {:?} {:?}", p.mesh.vertex_count(), p.make, p.indoors, b.surface.emission, b.surface.metallic, lo, hi);
        }
        println!("{} pieces, {points} points, {} lights", made.pieces.len(), made.lights.len());
        let mut walk = Walk::new()?;
        let middle = walk.site.room();
        for (mut at, half) in made.solids {
            assert!(room::surface(at.position).is_some_and(|(_, high)| high > -0.1), "{at:?}");
            at.position += middle;
            walk.world.add_collider_box(at, half)?;
        }
        walk.follow(Tour::way_in(walk.site))?;
        walk.follow(Tour::all_sides(walk.site))?;
        Ok(())
    }
}
