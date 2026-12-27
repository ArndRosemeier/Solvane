//! The animals that roam the land, followed frame by frame: no body and no
//! bone of one is somewhere else from one frame to the next
//! ([`engine::jitter`]). Whoever fights is followed in `bodies/unrest.rs`.
use engine::jitter::{JitterCheck, Line};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::world::WorldMap;
use std::sync::Arc;

pub const DT: f32 = 1.0 / 60.0;

/// A world without a picture, and the eye on everything that moves in it.
pub struct Watched {
    pub world: World,
    check: JitterCheck,
}

impl Watched {
    pub fn new() -> Self {
        Self { world: World::new(), check: JitterCheck::new(None) }
    }

    /// The camera stands at `eye`: the animals near it have a full body.
    pub fn from(&mut self, eye: Vec3) {
        self.world.look_first_person(eye, 0.0, 0.0);
    }

    /// The end of a frame, once everything has its place.
    pub fn frame(&mut self) {
        self.world.tick_crowds(DT);
        self.world.tick_animations(DT);
        self.check.look(&self.world, DT);
    }

    /// Fails when more than `left` jerks were seen.
    pub fn calm(&self, who: &str, left: u32) {
        let found: Vec<Line> = self.check.report();
        let times: u32 = found.iter().map(|l| l.find.times).sum();
        let list = found.iter().map(Line::to_string).collect::<Vec<_>>().join("\n");
        println!("{who}: {times} jerks\n{list}");
        assert!(times <= left, "{who}: {times} jerks, {left} before:\n{list}");
    }
}

pub fn land() -> Arc<Continent> {
    let map = WorldMap::load(&solvane_base::repo::data(), "veridia").unwrap();
    Arc::new(Continent::new(map, None, 16.0))
}

/// Somebody walks about a town, runs, and stands still a while.
fn stroll(i: usize) -> [f32; 2] {
    let t = i as f32 * DT;
    [(t * 0.11).sin() * 45.0, (t * 0.07).sin() * 45.0]
}

#[test]
#[ignore = "slow: a town with its animals"]
fn no_farm_animal_and_no_cat_jumps_or_shakes() {
    let root = solvane_base::repo::game();
    let land = land();
    let towns = crate::towns::MapTowns::new(land.clone());
    let town = towns.plan_of("oakhaven").unwrap();
    let mut seen = Watched::new();
    let mut stock = crate::livestock::Livestock::load(root).unwrap();
    let mut cats = crate::town_cats::TownCats::load(root, land.clone()).unwrap();
    let ground = solvane_areas::height_memo::Remembered::new(land);
    let ground = |x: f32, z: f32| ground.drawn_height(x, z);
    let animals = stock.plant(&mut seen.world, &town.plan, &ground, &mut vec![]).unwrap();
    while !cats.prepare_one(&mut seen.world).unwrap() {}
    let (_, n) = cats.plant(&mut seen.world, &town.plan, &town.cat_spots).unwrap();
    assert!(animals > 5 && n > 2, "{animals} animals, {n} cats");
    let [cx, cz] = town.plan.centre.map(|v| v as f32);
    for i in 0..60 * 90 {
        let [x, z] = stroll(i);
        let feet = Vec3::new(cx + x, ground(cx + x, cz + z), cz + z);
        seen.from(feet + Vec3::Y * 1.7);
        stock.tick(&mut seen.world, DT, &ground).unwrap();
        cats.tick(&mut seen.world, DT, feet, 1.0).unwrap();
        seen.frame();
    }
    seen.calm("a town's animals", 0);
}
