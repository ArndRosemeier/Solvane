//! The list points relative to the camera. It shares the minimap's floor
//! and the host's exact arrival areas. Bearings are not route instructions:
//! hunts and whatever lies in a dungeon have a [`super::guide::Guide`].
use crate::host::{Host, TALK_M};
use crate::townsfolk::Giver;
use crate::world_map::Floor;
use solvane_base::flat;
use super::*;
use solvane_rules::quests::{Destination, Lead};

pub struct Compass<'a> {
    pub host: &'a Host,
    pub floor: Option<&'a Floor>,
    pub givers: &'a [Giver],
    pub feet: [f32; 3],
    pub yaw: f32,
}

/// Where a stop is.
pub(super) struct Found {
    pub at: [f32; 3],
    /// Whoever is this near is there.
    pub reach: f32,
    /// On the floor the player's map shows.
    shown: bool,
    /// The very spot, not only the town or the land round it.
    pub exact: bool,
}

impl Compass<'_> {
    pub(super) fn find(&self, stop: Destination<'_>) -> Option<Found> {
        Some(match stop {
            // Too far off to stand in the world: the way to their town.
            Destination::Person(id) if self.floor.is_none() && self.givers.iter().all(|g| g.id != id) => {
                let home = self.host.quest_home(id)?;
                Found { at: [home.at[0], self.feet[1], home.at[1]], reach: home.radius, shown: true, exact: false }
            }
            Destination::Person(id) => {
                let giver = self.givers.iter().find(|g| g.id == id)?;
                let at = giver.feet.to_array();
                let shown = self.floor.map_or(!giver.in_underways(), |f| f.shows(at));
                Found { at, reach: TALK_M, shown, exact: true }
            }
            Destination::Place(id) => {
                let p = self.host.quest_place(id)?;
                Found { at: [p.at[0], self.feet[1], p.at[1]], reach: p.radius, shown: self.floor.is_none(), exact: false }
            }
            Destination::Fixture(id) => {
                let at = self.host.quest_fixture(id)?;
                let shown = self.floor.map_or_else(
                    // The buoy marks a surface approach even from the high road.
                    || id == solvane_rules::quests::fixtures::WATERPROOF_BOOK
                        || solvane_rules::quests::dives::find(id).is_some_and(|f| f.wet)
                        || solvane_rules::fight::same_floor(self.feet, at),
                    |f| f.shows(at),
                );
                Found { at, reach: 1., shown, exact: true }
            }
            Destination::Hunt(_) => return None,
        })
    }

    /// What to call a stop. `places`: the map's names.
    pub(super) fn name(&self, stop: Destination<'_>, places: &std::collections::BTreeMap<String, String>) -> Option<String> {
        match stop {
            Destination::Person(id) => Some(self.givers.iter().find(|g| g.id == id)?.name.clone()),
            Destination::Place(id) => places.get(id).cloned(),
            Destination::Fixture(_) | Destination::Hunt(_) => None,
        }
    }

    pub(crate) fn bearing(&self, stop: Destination<'_>) -> Option<f32> {
        let found = self.find(stop).filter(|f| f.shown)?;
        if flat::dist(found.at, self.feet) <= found.reach {
            return None;
        }
        crate::view::toward_deg(self.feet, self.yaw, found.at)
    }

    /// The spot itself on whatever floor it is, for what leads there step by
    /// step. None while only its town or its land is known.
    pub(crate) fn spot(&self, stop: Destination<'_>) -> Option<[f32; 3]> {
        self.find(stop).filter(|f| f.exact).map(|f| f.at)
    }
}

/// The next stop of quest `id`: of one not taken yet, whoever gives it.
pub(super) fn next_stop<'a>(book: &'a QuestBook, log: &QuestLog, lead: Option<&Lead<'a>>, id: &str) -> Option<Destination<'a>> {
    match lead {
        Some(l) => Some(Destination::Person(&l.quest.giver)),
        None => book.destination(log, id),
    }
}

impl QuestUi {
    /// Where the errand the player follows on the HUD leads next, if it is one spot.
    pub fn followed(&self, book: &QuestBook, log: &QuestLog, access: Access<'_>, compass: &Compass) -> Option<[f32; 3]> {
        let leads = self.hud_leads(book, log, access);
        let id = self.pages.preferred(log, &leads)?;
        let lead = leads.iter().find(|l| l.quest.id == id);
        compass.spot(next_stop(book, log, lead, id)?).or_else(|| self.guides.aloft(id))
    }
}
