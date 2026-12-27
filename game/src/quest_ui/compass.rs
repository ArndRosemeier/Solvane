//! The list points relative to the camera. It shares the minimap's floor
//! and the host's exact arrival areas. Bearings are not route instructions.
use crate::host::{Host, TALK_M};
use crate::townsfolk::Giver;
use crate::world_map::Floor;
use solvane_base::flat;
use solvane_rules::quests::Destination;

pub struct Compass<'a> {
    pub host: &'a Host,
    pub floor: Option<&'a Floor>,
    pub givers: &'a [Giver],
    pub feet: [f32; 3],
    pub yaw: f32,
}

impl Compass<'_> {
    pub(crate) fn bearing(&self, stop: Destination<'_>) -> Option<f32> {
        let (at, reach) = match stop {
            // Too far off to stand in the world: the way to their town.
            Destination::Person(id) if self.floor.is_none() && self.givers.iter().all(|g| g.id != id) => {
                let home = self.host.quest_home(id)?;
                ([home.at[0], self.feet[1], home.at[1]], home.radius)
            }
            Destination::Person(id) => {
                let giver = self.givers.iter().find(|g| g.id == id)?;
                let at = giver.feet.to_array();
                if !self.floor.map_or(!giver.in_underways(), |f| f.shows(at)) {
                    return None;
                }
                (at, TALK_M)
            }
            Destination::Place(id) if self.floor.is_none() => {
                let p = self.host.quest_place(id)?;
                ([p.at[0], self.feet[1], p.at[1]], p.radius)
            }
            Destination::Place(_) => return None,
            Destination::Fixture(id) => {
                let at = self.host.quest_fixture(id)?;
                if !self.floor.map_or_else(
                    // The buoy marks a surface approach even from the high road.
                    || id == solvane_rules::quests::fixtures::WATERPROOF_BOOK
                        || solvane_rules::quests::dives::find(id).is_some_and(|f| f.wet)
                        || solvane_rules::fight::same_floor(self.feet, at),
                    |f| f.shows(at),
                ) {
                    return None;
                }
                (at, 1.)
            }
        };
        if flat::dist(at, self.feet) <= reach {
            return None;
        }
        crate::view::toward_deg(self.feet, self.yaw, at)
    }
}
