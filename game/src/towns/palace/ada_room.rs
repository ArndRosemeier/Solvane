//! Ada's room at the end of the inverted arch. What it is made of, and where
//! each of her things stands, is in the calibration crate (`thirteenth_hour`,
//! `home`), where it can be walked and shot alone in seconds. Here it comes
//! into the palace. The ground underfoot is the house's own (`glass`).
use super::{Palace, Part, Seen};
use engine::prelude::*;
use thirteenth_hour::home::{Files, Home};

/// Pieces a call: its beds and bookcases are heavy.
const SOME: usize = 3;

pub(super) struct AdaRoom {
    home: Home,
}

impl AdaRoom {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let game = crate::game_root();
        let files = Files {
            assets: &game.join("assets"),
            textures: &crate::land::textures_dir(),
            list: &game.join("../data/looks/ada_room.json"),
        };
        Ok(Self { home: Home::prepare(files, house.arch().room())? })
    }
}

impl Part for AdaRoom {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        self.home.enter(world, SOME)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        self.home.step(world, see.now.seconds, see.eye)
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        None // It hides by itself, by the rooms of her home.
    }

    fn leave(&mut self, world: &mut World) {
        self.home.leave(world);
    }
}
