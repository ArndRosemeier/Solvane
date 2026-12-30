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

/// A mood, the middle of its room, and from how far off it can be seen.
struct Mood {
    part: Box<dyn Part>,
    at: Vec3,
    reach_m: f32,
}

pub(super) struct Rooms {
    moods: Vec<Mood>,
    there: usize,
}

impl Rooms {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let mut moods = vec![];
        let mut add = |room: &str, reach_m: f32, part: Box<dyn Part>| {
            moods.push(Mood { part, at: house.origin + house.decks[room].center, reach_m });
        };
        add("library", 60., Box::new(books::Books::prepare(house, "library", 10)?));
        add("index", 55., Box::new(books::Books::prepare(house, "index", 3)?));
        add("winter", 80., Box::new(winter::Winter::prepare(house)?));
        add("storm", 95., Box::new(thunder::Sulk::prepare(house)?));
        add("roses", 60., Box::new(roses::Roses::prepare(house)?));
        add("linen", 55., Box::new(linen::Linen::prepare(house)?));
        add("dressing", 55., Box::new(forms::Forms::prepare(house)?));
        Ok(Self { moods, there: 0 })
    }
}

impl Part for Rooms {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        if let Some(mood) = self.moods.get_mut(self.there) {
            self.there += usize::from(mood.part.enter(world)?);
        }
        Ok(self.there == self.moods.len())
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        for mood in &mut self.moods {
            if mood.at.distance(see.eye) < mood.reach_m {
                mood.part.step(world, see)?;
            }
        }
        Ok(())
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        Some(self.moods.iter().filter_map(|m| m.part.indoors()).flatten().collect())
    }

    fn leave(&mut self, world: &mut World) {
        for mood in &mut self.moods {
            mood.part.leave(world);
        }
    }

    fn voices(&self) -> Vec<(&'static str, Vec3)> {
        self.moods.iter().flat_map(|m| m.part.voices()).collect()
    }
}
