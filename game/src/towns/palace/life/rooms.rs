//! Rooms with a temper: books that fly home, a winter that leaks, a cloud
//! that sulks, roses that snap, linen that folds itself and dress forms
//! that turn round behind one's back. Each keeps still while nobody is near.
use super::*;
use engine::ease::{ease, smoothstep};
use engine::rng::{mix64, unit_of_u64, SplitMix64 as Rng};
use std::f32::consts::{PI, TAU};

mod books;
mod forms;
mod linen;
mod roses;
pub mod supple;
mod thunder;
mod winter;

fn vec(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn at(p: Vec3) -> Place {
    Place::new(p.x, p.y, p.z)
}
/// A number from 0 to 1 that is the same on every seat.
fn dice(a: i64, b: u64) -> f32 {
    unit_of_u64(mix64((a as u64).wrapping_mul(0x9e37_79b9).wrapping_add(b << 40)))
}

/// A part of one room, from how far off its middle it can be seen moving.
struct Mood {
    part: Box<dyn Part>,
    at: Vec3,
    reach_m: f32,
}

/// Each of them, with the rooms it plays in.
pub(super) fn prepare(house: &Palace) -> EngineResult<Vec<(&'static [&'static str], Box<dyn Part>)>> {
    let mut moods = vec![];
    let mut add = |rooms: &'static [&'static str], reach_m: f32, part: Box<dyn Part>| {
        let at = house.origin + house.decks[rooms[0]].center;
        let mood: Box<dyn Part> = Box::new(Mood { part, at, reach_m });
        moods.push((rooms, mood));
    };
    add(&["library"], 60., Box::new(books::Books::prepare(house, "library", 10)?));
    add(&["index"], 55., Box::new(books::Books::prepare(house, "index", 3)?));
    let winter = Box::new(winter::Winter::prepare(house)?);
    add(&["winter", "lightning", "laboratory"], 80., winter);
    add(&["storm"], 95., Box::new(thunder::Sulk::prepare(house)?));
    add(&["roses"], 60., Box::new(roses::Roses::prepare(house)?));
    add(&["linen"], 55., Box::new(linen::Linen::prepare(house)?));
    add(&["dressing"], 55., Box::new(forms::Forms::prepare(house)?));
    Ok(moods)
}

impl Part for Mood {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        self.part.enter(world)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        if self.at.distance(see.eye) < self.reach_m {
            self.part.step(world, see)?;
        }
        Ok(())
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        self.part.indoors()
    }

    fn leave(&mut self, world: &mut World) {
        self.part.leave(world);
    }

    fn voices(&self) -> Vec<(&'static str, Vec3)> {
        self.part.voices()
    }
}
