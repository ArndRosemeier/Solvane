//! Where a character can be put down in the world: a new character's home
//! town (`data/world/<continent>/starts.json`) and the GM gate's list of
//! places that are ready to test (`destinations.json`).
//!
//! Both say *where* with a [`Spot`]: a map place, a house of a town, a mob
//! camp, a wild herd or a bare point. The game turns a spot into feet and a
//! facing (`game/src/gate.rs`), because that needs the town plans, the camps
//! and the herds; this file only reads the data and checks it against the
//! map, so a spot that names a place the map does not have fails a test.

use crate::world::WorldMap;
use crate::{read, AreaError};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The spots of a town one can ask for by name: where its roads meet the
/// market, outside it on a road, or before the door of an open house.
pub const TOWN_SPOTS: [&str; 8] = [
    "market", "gate", "canopy", "inn", "temple", "smithy", "bakery", "hall",
];

/// A place to stand, and the way one faces there. Exactly one of `place`,
/// `camp`, `entrance`, `pocket` and `at` anchors it (`wildlife` looks from a `place`
/// or `at`).
#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct Spot {
    /// A place of the map (`map.json` place id). A town the game builds:
    /// its `spot`, the market if none is named. Any other place: `back_m`
    /// before it, facing it.
    #[serde(default)]
    pub place: Option<String>,
    /// In a town, one of [`TOWN_SPOTS`] or `venue:<id>`.
    #[serde(default)]
    pub spot: Option<String>,
    /// A mob camp (`encounters.json` camp id): `back_m` before it, facing it.
    #[serde(default)]
    pub camp: Option<String>,
    /// The way into a built dungeon: a warren's id (Gnollcrag, a hollow of
    /// `hollows.json`, a delve of `delves.json`) stands `back_m` (8) before
    /// its mouth, facing in; `blighted_abbey_of_saint_veyn` and
    /// `thornwall_estate` stand at their road's end, facing the gate.
    #[serde(default)]
    pub entrance: Option<String>,
    /// A pocket of `pockets.json`: outside its rim, looking at it (from the
    /// south, or the first side that is dry land).
    #[serde(default)]
    pub pocket: Option<String>,
    /// A wild kind (`wildlife.json`): the nearest group of it to `place` or
    /// `at`, `back_m` before it, facing it.
    #[serde(default)]
    pub wildlife: Option<String>,
    /// A bare point, x and z (metres, the map's frame).
    #[serde(default)]
    pub at: Option<[f32; 2]>,
    /// For a point under the land: the rough height of the dungeon floor
    /// to stand on (the game finds the floor near it). Left out: the ground.
    #[serde(default)]
    pub y: Option<f32>,
    /// The way one faces on arrival (Engine yaw: 0 south, 90 east, 180
    /// north, 270 west). For a place, camp or herd it is also the side one
    /// comes from: one stands `back_m` before the thing, looking at it.
    /// North when left out; a town's spots have their own facing.
    #[serde(default)]
    pub yaw_deg: Option<f32>,
    /// How far before the thing one stands, metres.
    #[serde(default)]
    pub back_m: Option<f32>,
    /// Why here (free text).
    #[serde(default)]
    pub note: String,
}

impl Spot {
    /// Preserve the height returned by the town planner on arrival.
    pub fn raised(spot: &str) -> bool {
        spot == "canopy" || spot.starts_with("venue:")
    }

    /// What is wrong with the spot on `map`, as sentences (`what` names it).
    pub fn problems(&self, map: &WorldMap, what: &str) -> Vec<String> {
        let mut out = vec![];
        let place = match &self.place {
            Some(id) => {
                let p = map.places.iter().find(|p| &p.id == id);
                if p.is_none() {
                    out.push(format!("{what}: no place `{id}` on the map"));
                }
                p
            }
            None => None,
        };
        let anchors = [
            self.place.is_some() && self.wildlife.is_none(),
            self.camp.is_some(),
            self.entrance.is_some(),
            self.pocket.is_some(),
            self.at.is_some() && self.wildlife.is_none(),
            self.wildlife.is_some(),
        ]
        .iter()
        .filter(|a| **a)
        .count();
        if anchors != 1 {
            out.push(format!(
                "{what}: needs exactly one of place, camp, entrance, pocket, at or wildlife (wildlife with a place or at to look from)"
            ));
        }
        if self.wildlife.is_some() && self.place.is_some() == self.at.is_some() {
            out.push(format!(
                "{what}: wildlife needs a place or at to look from, not both"
            ));
        }
        if let Some(s) = &self.spot {
            if let Some(id) = s.strip_prefix("venue:") {
                if place.and_then(|p| p.venue(id)).is_none() {
                    out.push(format!("{what}: unknown venue {id}"));
                }
            } else if !TOWN_SPOTS.contains(&s.as_str()) {
                out.push(format!(
                    "{what}: unknown spot `{s}` (one of {TOWN_SPOTS:?})"
                ));
            }
            if self.wildlife.is_some() || place.is_some_and(|p| p.kind != "settlement") {
                out.push(format!("{what}: spot `{s}` needs a settlement place"));
            }
            if s == "canopy" && place.is_some_and(|p| p.canopy.is_none()) {
                out.push(format!("{what}: an upper crossing needs a canopy town"));
            }
            if self.place.is_none() {
                out.push(format!("{what}: spot `{s}` needs a place"));
            }
        }
        if self.y.is_some() && self.at.is_none() {
            out.push(format!("{what}: y goes with at"));
        }
        if let Some(at) = self.at {
            let [x0, z0, x1, z1] = map.bounds;
            let on_map = (x0..=x1).contains(&at[0]) && (z0..=z1).contains(&at[1]);
            if !on_map && !map.in_a_realm(at) {
                out.push(format!("{what}: at {at:?} is off the map"));
            }
        }
        if self.back_m.is_some_and(|b| !(0.0..=500.0).contains(&b)) {
            out.push(format!("{what}: back_m must be within 0..500"));
        }
        out
    }
}

/// `starts.json`: regional destinations and an optional shared start.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Starts {
    pub note: String,
    /// When set, every new character arrives at this people's destination.
    #[serde(default)]
    pub default_from: Option<String>,
    /// By people (`races.json` id).
    pub peoples: BTreeMap<String, Spot>,
}

impl Starts {
    /// Loads `data/world/<continent>/starts.json`.
    pub fn load(data: &Path, continent: &str) -> Result<Starts, AreaError> {
        let folder = continent.to_lowercase();
        let starts: Self = read(&data.join("world").join(folder).join("starts.json"))?;
        starts.shared()?;
        Ok(starts)
    }

    /// The start all peoples share, if there is one (Cinderwick's market).
    pub fn shared(&self) -> Result<Option<&Spot>, AreaError> {
        self.default_from
            .as_ref()
            .map(|id| {
                self.peoples
                    .get(id)
                    .ok_or_else(|| AreaError(format!("starts.json: unknown default_from `{id}`")))
            })
            .transpose()
    }

    /// Keep historical routes available for regional tests and comparisons.
    pub fn regional(mut self) -> Self {
        self.default_from = None;
        self
    }

    /// Where a new character of `people` begins. A shared start must never
    /// let a misspelled or unconfigured people past validation.
    pub fn of(&self, people: &str) -> Result<&Spot, AreaError> {
        let regional = self
            .peoples
            .get(people)
            .ok_or_else(|| AreaError(format!("starts.json: no start for the people `{people}`")))?;
        Ok(self.shared()?.unwrap_or(regional))
    }

    /// What is wrong, as sentences: every one of `peoples` starts somewhere,
    /// in a settlement of the map.
    pub fn problems<'a>(
        &self,
        map: &WorldMap,
        peoples: impl IntoIterator<Item = &'a str>,
    ) -> Vec<String> {
        let mut out = vec![];
        if let Err(e) = self.shared() {
            out.push(e.0);
        }
        let known: BTreeSet<&str> = peoples.into_iter().collect();
        for p in &known {
            if !self.peoples.contains_key(*p) {
                out.push(format!("starts.json: no start for the people `{p}`"));
            }
        }
        for (people, spot) in &self.peoples {
            let what = format!("starts.json `{people}`");
            if !known.contains(people.as_str()) {
                out.push(format!("{what}: not a people of races.json"));
            }
            out.extend(spot.problems(map, &what));
            let town = spot
                .place
                .as_ref()
                .and_then(|id| map.places.iter().find(|p| &p.id == id))
                .is_some_and(|p| p.kind == "settlement");
            if !town {
                out.push(format!("{what}: a start is a settlement of the map"));
            }
        }
        out
    }
}

/// A heading of the GM gate's list.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub id: String,
    pub name: String,
}

/// One line of the GM gate's list.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Destination {
    pub id: String,
    /// As the list shows it.
    pub name: String,
    /// The heading it stands under (a [`Group`] id).
    pub group: String,
    #[serde(rename = "where")]
    pub spot: Spot,
}

/// `destinations.json`: the places that are ready to test, for the GM gate.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Destinations {
    pub note: String,
    pub groups: Vec<Group>,
    pub destinations: Vec<Destination>,
}

impl Destinations {
    /// Loads `data/world/<continent>/destinations.json`.
    pub fn load(data: &Path, continent: &str) -> Result<Destinations, AreaError> {
        let folder = continent.to_lowercase();
        read(&data.join("world").join(folder).join("destinations.json"))
    }

    /// The destinations under a heading, in the file's order.
    pub fn of_group<'a>(&'a self, group: &'a str) -> impl Iterator<Item = &'a Destination> {
        self.destinations.iter().filter(move |d| d.group == group)
    }

    /// What is wrong, as sentences: ids once each, headings known, every
    /// spot good on `map`.
    pub fn problems(&self, map: &WorldMap) -> Vec<String> {
        let mut out = vec![];
        let mut groups = BTreeSet::new();
        for g in &self.groups {
            if !groups.insert(g.id.as_str()) {
                out.push(format!("destinations.json: group `{}` twice", g.id));
            }
        }
        let mut ids = BTreeSet::new();
        for d in &self.destinations {
            let what = format!("destinations.json `{}`", d.id);
            if !ids.insert(d.id.as_str()) {
                out.push(format!("{what}: listed twice"));
            }
            if !groups.contains(d.group.as_str()) {
                out.push(format!("{what}: unknown group `{}`", d.group));
            }
            if d.name.trim().is_empty() {
                out.push(format!("{what}: needs a name"));
            }
            out.extend(d.spot.problems(map, &what));
        }
        out
    }
}
