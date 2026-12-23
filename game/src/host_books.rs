//! What a host knows of its world's named people: who they are and their quests, the
//! places those send players to, and what each town's vendors lay out. The host's own
//! world and every co-op guest's copy take all of it in one step ([`Host::set_books`]):
//! a guest without the markets found every vendor's table empty, and without the places
//! had no direction to them.

use super::quests::{quest_places, QuestPlace};
use super::Host;
use solvane_areas::world::WorldMap;
use solvane_rules::quests::QuestBook;
use solvane_rules::trade::Market;
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone)]
pub struct Books {
    pub quests: Arc<QuestBook>,
    places: Vec<QuestPlace>,
    markets: BTreeMap<String, Market>,
}

impl Books {
    /// The books of the world `map` shows: a quest that sends players to a place the map
    /// does not have is an error.
    pub fn of(map: &WorldMap, quests: Arc<QuestBook>) -> Result<Books, String> {
        // Every town's market: its region's level band, and whether it is a capital.
        let markets = (map.places.iter())
            .filter(|p| p.culture.is_some())
            .filter_map(|p| {
                let r = map.regions.iter().find(|r| r.id == p.region)?;
                let capital = p.size.as_deref() == Some("capital");
                Some((
                    p.id.clone(),
                    Market {
                        levels: r.levels,
                        capital,
                    },
                ))
            })
            .collect();
        Ok(Books {
            places: quest_places(map, &quests)?,
            quests,
            markets,
        })
    }

    /// The people alone, for a scene without a map: no vendor has a table there and no
    /// quest place can be reached.
    pub fn people_only(quests: Arc<QuestBook>) -> Books {
        Books {
            quests,
            places: vec![],
            markets: BTreeMap::new(),
        }
    }

    /// The places quests send players to.
    pub fn places(&self) -> &[QuestPlace] {
        &self.places
    }
}

impl Host {
    pub fn set_books(&mut self, books: &Books) {
        self.set_quests(books.quests.clone());
        self.set_quest_places(books.places.clone());
        self.set_markets(books.markets.clone());
    }
}
