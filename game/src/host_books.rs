//! What a host knows of its world's named people: who they are and their quests, the
//! places those send players to, and what each town's vendors lay out. The host's own
//! world and every co-op guest's copy take all of it in one step ([`Host::set_books`]):
//! a guest without the markets found every vendor's table empty, and without the places
//! had no direction to them.

use super::quests::{quest_homes, quest_places, QuestHome, QuestPlace};
use super::Host;
use solvane_areas::dungeon::Warren;
use solvane_areas::fronts::Front;
use solvane_areas::life::HeldPlace;
use solvane_areas::world::WorldMap;
use solvane_rules::quests::QuestBook;
use solvane_rules::trade::Market;
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone)]
pub struct Books {
    pub quests: Arc<QuestBook>,
    places: Vec<QuestPlace>,
    homes: Vec<QuestHome>,
    markets: BTreeMap<String, Market>,
    /// Where the people of the permanent camps stand.
    camps: Vec<(String, [f32; 3])>,
    /// Who moves about, and how far from their post (`with_roams`).
    roams: BTreeMap<String, f32>,
    /// The world's war fronts (`with_fronts`).
    fronts: Arc<Vec<Front>>,
    /// The places that change hands (`with_held`).
    held: Arc<Vec<HeldPlace>>,
}

impl Books {
    /// The books of the world `map` shows: a quest that sends players to a place the map
    /// does not have is an error.
    pub fn of(map: &WorldMap, quests: Arc<QuestBook>, ground: impl Fn(f32, f32) -> f32) -> Result<Books, String> {
        // Every town's market: its region's level band, and whether it is a capital.
        let markets = (map.places.iter())
            .filter(|p| p.culture.is_some())
            .filter_map(|p| {
                let r = map.regions.iter().find(|r| r.id == p.region)?;
                let capital = p.size.as_deref() == Some("capital");
                Some((p.id.clone(), Market { levels: r.levels, capital }))
            })
            .collect();
        let camps = crate::camps::outposts::everyone(map, &quests, ground)?;
        Ok(Books { places: quest_places(map, &quests)?, homes: quest_homes(map, &quests)?, quests, markets, camps, roams: Default::default(), fronts: Default::default(), held: Default::default() })
    }

    /// The people alone, for a scene without a map: no vendor has a table there and no
    /// quest place can be reached.
    pub fn people_only(quests: Arc<QuestBook>) -> Books {
        Books { quests, places: vec![], homes: vec![], markets: BTreeMap::new(), camps: vec![], roams: Default::default(), fronts: Default::default(), held: Default::default() }
    }

    /// And those who hold the doors of the realms, inside them.
    pub fn with_realms(mut self, dungeons: &[Arc<Warren>]) -> Books {
        self.camps.extend(crate::realm::keepers(dungeons, &self.quests).map(|(p, end)| (p.id.clone(), end.at)));
        self
    }

    /// And whoever has a post in a dungeon: where they stand, what their wares
    /// are for, and where the way to them begins.
    pub fn with_dungeons(mut self, dungeons: &[Arc<Warren>]) -> Result<Books, String> {
        crate::dungeon::people::check(dungeons, &self.quests)?;
        let quests = self.quests.clone();
        for (p, w, post) in crate::dungeon::people::keepers(dungeons, &quests) {
            self.camps.push((p.id.clone(), post.at));
            self.markets.insert(p.id.clone(), Market { levels: post.levels, capital: false });
            let door = w.discovery_pins().next().map_or(post.at, |m| m.at);
            self.homes.push(QuestHome { person: p.id.clone(), place: w.file().name.clone(), at: [door[0], door[2]], radius: 25. });
        }
        Ok(self)
    }

    /// And how far those go who do not stay at their post.
    pub fn with_roams(self, folk: &crate::townsfolk::FolkSpec) -> Books {
        Books { roams: folk.roams(), ..self }
    }

    pub fn with_fronts(self, fronts: Arc<Vec<Front>>) -> Books {
        Books { fronts, ..self }
    }

    pub fn with_held(self, held: Arc<Vec<HeldPlace>>) -> Books {
        Books { held, ..self }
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
        self.set_quest_homes(books.homes.clone());
        self.set_markets(books.markets.clone());
        self.set_fronts(books.fronts.clone());
        self.set_held_places(books.held.clone());
        self.set_quest_roams(books.roams.clone());
        for (id, feet) in &books.camps {
            self.set_quest_person(id, *feet);
        }
    }
}
