//! What moves, glows and sounds in the Palace of the Thirteenth Hour. The
//! house itself (`glass`) stands still and comes off the shelf. Each part here
//! is made on the town's worker beside it, comes in piece by piece after it
//! and goes with it. What moves goes by the world's clock wherever it can, so
//! that a party sees the same without a message.
use super::*;
use crate::towns::Moment;
use solvane_rules::quests::QuestLog;
use std::collections::VecDeque;

#[path = "ada_room.rs"]
mod ada_room;
mod clockwork;
mod crockery;
mod kitchen;
mod panes;
mod pots;
mod rails;
mod rooms;
mod traces;

/// The quest that seats Theodric at his table: after it the house is at peace.
pub(crate) const FINALE: &str = "th_supper";

/// What the local player brings along: whose eyes the house is seen with.
#[derive(Clone, Copy, Debug, Default)]
pub struct Onlooker<'a> {
    pub feet: Option<Vec3>,
    /// Where the errand they follow leads next, if it leads to one spot.
    pub lead: Option<Vec3>,
    pub quests: Option<&'a QuestLog>,
}

impl Onlooker<'_> {
    /// True once the player has done the quest `id`.
    pub fn done(&self, id: &str) -> bool {
        self.quests.is_some_and(|log| log.done.contains(id))
    }
}

/// One frame as the house sees it. Places are the world's.
pub(in crate::towns) struct Seen<'a> {
    pub dt: f32,
    pub now: Moment,
    pub daylight: f32,
    pub eye: Vec3,
    pub who: Onlooker<'a>,
    /// Sounds that begin now: names of `ambience.landmarks` in data/sounds.json.
    pub heard: &'a mut Vec<(&'static str, Vec3)>,
}

/// One thing the house does by itself. Made whole on the worker by its
/// `prepare(&Palace)`; the calls here are the owner's and stay small.
pub(in crate::towns) trait Part: Send {
    /// Puts a small piece of it into the world; true once all of it is there.
    fn enter(&mut self, world: &mut World) -> EngineResult<bool>;
    /// A frame. Only after `enter` is through.
    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()>;
    /// Takes all of it out again, whatever has come in so far.
    fn leave(&mut self, world: &mut World);
    /// What sounds all the time: kinds of `ambience.emitters` in data/sounds.json.
    fn voices(&self) -> Vec<(&'static str, Vec3)> {
        vec![]
    }
}

pub(in crate::towns) struct Life {
    parts: Vec<Box<dyn Part>>,
    /// How many of `parts` are in the world.
    there: usize,
}

impl Life {
    /// On the town's worker.
    pub(in crate::towns) fn prepare(house: &Palace) -> EngineResult<Self> {
        Ok(Self {
            parts: vec![
                Box::new(clockwork::Clockwork::prepare(house)?),
                Box::new(rails::Rails::prepare(house)?),
                Box::new(crockery::Crockery::prepare(house)?),
                Box::new(kitchen::Kitchen::prepare(house)?),
                Box::new(rooms::Rooms::prepare(house)?),
                Box::new(pots::Pots::prepare(house)?),
                Box::new(panes::Panes::prepare(house)?),
                Box::new(traces::Traces::prepare(house)?),
                Box::new(ada_room::AdaRoom::prepare(house)?),
            ],
            there: 0,
        })
    }

    /// One piece; true once the whole of it is in.
    pub(in crate::towns) fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        if let Some(part) = self.parts.get_mut(self.there) {
            self.there += usize::from(part.enter(world)?);
        }
        Ok(self.there == self.parts.len())
    }

    pub(in crate::towns) fn voices(&self) -> impl Iterator<Item = (&'static str, Vec3)> + '_ {
        self.parts.iter().flat_map(|part| part.voices())
    }

    pub(in crate::towns) fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        self.parts.iter_mut().try_for_each(|part| part.step(world, see))
    }

    /// One part a call; true once all are out.
    pub(in crate::towns) fn leave(&mut self, world: &mut World) -> bool {
        if let Some(mut part) = self.parts.pop() {
            part.leave(world);
        }
        self.parts.is_empty()
    }
}

/// Moving props of one part: made on the worker, spawned a few a frame, then
/// moved by their number (the order they were added in). They stop nobody.
#[derive(Default)]
pub(super) struct Cast {
    ready: VecDeque<(Thing, Place)>,
    /// One for each surface of a thing.
    ids: Vec<Vec<EntityId>>,
}

/// One thing that moves as a whole, a mesh for each of its surfaces.
#[derive(Clone)]
pub(super) struct Thing(Vec<PreparedMesh>);

impl From<PreparedMesh> for Thing {
    fn from(mesh: PreparedMesh) -> Self {
        Self(vec![mesh])
    }
}

impl Cast {
    /// `at` is where it stands first, in the world's metres.
    pub fn add(&mut self, thing: impl Into<Thing>, at: Place) -> usize {
        self.ready.push_back((thing.into(), at));
        self.ready.len() - 1
    }

    /// Up to `some` of them; true once all are in.
    pub fn enter(&mut self, world: &mut World, some: usize) -> EngineResult<bool> {
        for _ in 0..some {
            let Some((thing, at)) = self.ready.pop_front() else { break };
            let mut ids = vec![];
            for mesh in thing.0 {
                let id = world.place_prepared(mesh, at)?;
                ids.push(id);
                world.set_exterior(id, true)?;
                world.set_passable(id, true)?;
            }
            self.ids.push(ids);
        }
        Ok(self.ready.is_empty())
    }

    /// The first mesh of it.
    pub fn id(&self, k: usize) -> EntityId {
        self.ids[k][0]
    }

    pub fn put(&self, world: &mut World, k: usize, at: Place) -> EngineResult<()> {
        self.ids[k].iter().try_for_each(|id| world.set_place(*id, at))
    }

    /// Shows it or hides it, without its shadow.
    pub fn show(&self, world: &mut World, k: usize, seen: bool) -> EngineResult<()> {
        self.ids[k].iter().try_for_each(|id| world.set_unseen(*id, !seen))
    }

    pub fn leave(&mut self, world: &mut World) {
        self.ready.clear();
        for id in self.ids.drain(..).flatten() {
            world.despawn(id);
        }
    }
}

/// A model of the palace's own (`cup`), its foot at the origin, a gear its axle.
/// In the surfaces of the house itself.
fn prop(name: &str) -> EngineResult<Thing> {
    Ok(Thing(glass::props::dressed(name)?.into_iter().map(Mesh::prepare).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The things that live there stand in the furnished rooms: nothing of
    /// theirs lies in one plane with the house or with another of them.
    #[test]
    #[ignore = "slow: furnishes the whole palace and searches it for faults"]
    fn nothing_that_lives_there_flickers_against_the_house() -> EngineResult<()> {
        let land = crate::land::game_continent(solvane_base::repo::data(), crate::land::game_area()?, 8.)?;
        let house = Palace::survey(&land).unwrap();
        let mut world = World::new();
        house.build()?.show(&mut world)?;
        let mut life = Life::prepare(&house)?;
        while !life.enter(&mut world)? {}
        let mut heard = vec![];
        let mut see = Seen {
            dt: 1. / 60.,
            now: Moment { hours: 12., seconds: 600., ..Moment::default() },
            daylight: 1.,
            eye: house.origin + house.decks["kitchen"].center + Y * 1.7,
            who: Onlooker::default(),
            heard: &mut heard,
        };
        life.step(&mut world, &mut see)?;
        // What waits for its hour waits far below, unseen.
        let floor = glass::in_a_floor(&house);
        let hidden = |p: Vec3| p.y < house.origin.y - 100. || floor(p);
        let scan = engine::world::WorldScan { max_triangles: 60_000_000, ..Default::default() };
        let found = world.find_z_fighting_with(&scan);
        // What the house is built of has names, and a test of its own (`glass`).
        let theirs = |i: u32| found.source_name(i).starts_with("entity");
        let bad: Vec<_> = (found.spots(2.).into_iter())
            .filter(|s| !s.same_look && s.area > 0.02 && s.sources.into_iter().any(theirs))
            .filter(|s| !hidden((s.at + s.normal * 0.05).as_vec3()))
            .map(|s| format!("{:.2} m² at {:.2}, {:?}", s.area, s.at, s.sources.map(|i| found.source_name(i))))
            .collect();
        assert!(bad.is_empty(), "{bad:#?}");
        Ok(())
    }

    /// Every part comes in, lives through a day for somebody who walks the
    /// house, and leaves nothing behind.
    #[test]
    #[ignore = "slow: the whole continent, and every part made anew"]
    fn what_lives_in_the_palace_comes_and_goes() {
        let root = solvane_base::repo::data();
        let land = crate::land::game_continent(&root, crate::land::game_area().unwrap(), 8.).unwrap();
        let house = Palace::survey(&land).unwrap();
        let mut world = World::new();
        let before = world.entity_count();
        let mut life = Life::prepare(&house).unwrap();
        while !life.enter(&mut world).unwrap() {}
        let log = QuestLog::default();
        let mut heard = vec![];
        let rooms: Vec<Vec3> = house.decks.values().map(|d| house.origin + d.center).collect();
        for (i, at) in rooms.iter().cycle().take(400).enumerate() {
            let seconds = i as f64 * 5.3;
            let hours = (i as f64 * 0.06).rem_euclid(24.);
            let mut see = Seen {
                dt: 1. / 60.,
                now: Moment { hours, seconds, ..Moment::default() },
                daylight: crate::town_cats::daylight(hours as f32),
                eye: *at + Y * 1.7,
                who: Onlooker { feet: Some(*at), lead: Some(rooms[0]), quests: Some(&log) },
                heard: &mut heard,
            };
            life.step(&mut world, &mut see).unwrap();
        }
        while !life.leave(&mut world) {}
        assert_eq!(world.entity_count(), before);
    }
}
