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
mod lantern;
mod makings;
mod porch;
mod shell;
mod windows;

/// Whoever is farther off than this sees the body of the room and light in its
/// windows, not its inside: two million corners, which much of the palace's
/// crown would draw all the time. The passage to it begins 30 m from its middle.
const INDOORS_M: f32 = 38.;
/// Whoever was that near and steps back still sees it for this much longer.
const LINGER_M: f32 = 3.;
/// Its many small lamps burn only for those in it or at its windows.
const LAMPS_M: f32 = 34.;
/// How bright the small sun in its middle is.
const SUN: f32 = 40.;

pub(crate) fn brass() -> Color {
    rgb(255, 222, 150)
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

/// A plant's levels of detail, each to the distance it is drawn to.
pub(crate) type Levels = Vec<(PreparedMesh, f32)>;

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
    pub plants: Vec<(Levels, Vec<Place>)>,
    pub fires: Vec<(Vec3, Vec3)>,
    /// Lit panes for those too far off to see the room behind them.
    pub afar: Mesh,
    /// What stands where, for a test to name.
    #[cfg(test)]
    pub named: Vec<(String, Place)>,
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
    plants: Vec<(Levels, Vec<Place>)>,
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
        let seen = far < INDOORS_M + if self.seen { LINGER_M } else { 0. };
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
            // Her lamps are low, so the picture is bright: a fire as strong as
            // out of doors would be white.
            let fire = ParticleEmitter::flames(at, 0.42)
                .with_color(rgba(255, 120, 34, 120))
                .with_emissive_intensity(1.1)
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
    use engine::zfight::ZFightCheck;

    /// No two faces lie in one plane, but for those of the palace's own models.
    fn nothing_flickers(made: &Made, files: Files<'_>) -> EngineResult<()> {
        let mut faults = vec![];
        let mut models = std::collections::BTreeMap::new();
        for (what, at) in &made.named {
            let Some(name) = what.strip_prefix("prop:") else { continue };
            if !models.contains_key(name) {
                let own = heap::Heap::default().model(files, name)?.own_clashes();
                if !own.is_empty() {
                    println!("{name} itself: {} clashes", own.len());
                }
                models.insert(name, own);
            }
            faults.extend(models[name].iter().map(|&p| at.to_matrix().transform_point3(p)));
        }
        let mut check = ZFightCheck::new();
        for (i, piece) in made.pieces.iter().enumerate() {
            check.add_built(format!("piece {i}"), piece.mesh.built(), piece.at.to_matrix());
        }
        let report = check.run();
        let spots: Vec<_> = report.spots(0.3).into_iter().filter(|c| !c.same_look && faults.iter().all(|f| f.distance(c.at.as_vec3()) > 0.3)).collect();
        for c in &spots {
            let p = c.at.as_vec3();
            let from = |at: &Place| at.to_matrix().inverse().transform_point3(p);
            let near = made.named.iter().min_by(|a, b| a.1.position.distance(p).total_cmp(&b.1.position.distance(p)));
            let near = near.map(|(name, at)| format!("{name} at {:.2} up {:.2}", from(at), at.to_matrix().inverse().transform_vector3(c.normal.as_vec3()).normalize()));
            println!("{:.4} m2 {p:.1} gap {:.4} {} {} {:?} of {}", c.area, c.gap, report.source_name(c.sources[0]), report.source_name(c.sources[1]), c.colors, near.unwrap_or_default());
        }
        assert!(spots.is_empty(), "{} spots", spots.len());
        Ok(())
    }

    /// With all of it in the way one still gets round, nothing she made is
    /// inside out, and it all stands in the room.
    #[test]
    #[ignore = "slow: loads every model and picture of the room"]
    fn a_walk_past_all_she_owns() -> EngineResult<()> {
        let repo = solvane_base::repo::root();
        let (assets, textures) = (repo.join("game/assets"), repo.join("calibration/assets/textures"));
        let list = repo.join("data/looks/ada_room.json");
        let files = Files { assets: &assets, textures: &textures, list: &list };
        let made = made(files)?;
        let mut points = 0;
        for (i, piece) in made.pieces.iter().enumerate() {
            points += piece.mesh.vertex_count();
            let wrong = engine::inside_out::find(piece.mesh.built());
            let one = wrong.first().map(|s| s.centre());
            assert!(piece.make != Make::Plain || wrong.is_empty(), "piece {i} at {:?}: {} from {one:?}", piece.at, wrong.len());
        }
        println!("{} pieces, {points} points, {} lights", made.pieces.len(), made.lights.len());
        nothing_flickers(&made, files)?;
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

    /// Arnd (2026-12-30): "completely stuck, cant move an inch. jumping tells
    /// me i am in the air, but not falling." Whoever jumps down between two
    /// things stands there, and gets out again without being put back.
    #[test]
    #[ignore = "slow: loads every model of the room, then hours of running about"]
    fn nobody_ever_hangs_between_her_things() -> EngineResult<()> {
        let repo = solvane_base::repo::root();
        let (assets, textures) = (repo.join("game/assets"), repo.join("calibration/assets/textures"));
        let list = repo.join("data/looks/ada_room.json");
        let made = made(Files { assets: &assets, textures: &textures, list: &list })?;
        let mut hung = 0;
        for seed in 0..60 {
            let mut walk = Walk::new()?;
            let middle = walk.site.room();
            for &(mut at, half) in &made.solids {
                at.position += middle;
                walk.world.add_collider_box(at, half)?;
            }
            walk.follow(Tour::way_in(walk.site))?;
            let found = walk.wander(seed, 20000)?;
            for (_, what) in &found {
                println!("{seed}: {what}");
            }
            hung += found.len() + walk.me.put_back;
        }
        assert_eq!(hung, 0);
        Ok(())
    }
}
