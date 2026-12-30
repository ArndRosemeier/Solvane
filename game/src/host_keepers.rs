//! The wizards at the Way-Spires (`services.json` `way_keeper`): a gate to the grave of who
//! asks (Arnd, 2026-12-29), for one silver or on credit, and the one free way to a shore no
//! other public way leads to.
//!
//! Every wizard keeps a tab of their own (`Kit::gate_debts`): who owes one gets no second gate
//! there until it is paid, but may still ask another.

use super::{ahead, upward, node_end, Access, DoorEnd, DoorLook, Doorway, TravelNode, DOOR_AHEAD_M};
use crate::host::{interaction_distance, Desk, DeskOffer, Event, Host, Refused};
use crate::intent::PlayerId;
use solvane_base::flat;
use solvane_rules::data::TravelNetwork;
use solvane_rules::fight::same_floor;
use solvane_rules::inventory::ItemOp;
use solvane_rules::quests::Person;
use solvane_rules::services::{Offer, PublicGate, ServiceKind};
use std::collections::{BTreeSet, HashSet, VecDeque};

/// `Doorway::to` of a gate to a grave.
pub const TO_GRAVE: &str = "gravestone";
/// A grave this near needs no gate (m).
const GRAVE_HERE_M: f32 = 30.0;
/// The gate stands so far from the stone and lets its walkers out towards it (m).
const STONE_AHEAD_M: f32 = 2.5;
/// Two doorways, or a doorway and the stone, keep this far apart (m).
const APART_M: f32 = 2.0;
/// The ways a doorway may face, the best first.
const ROUND: [f32; 8] = [0.0, 45.0, -45.0, 90.0, -90.0, 135.0, -135.0, 180.0];
/// Room beside the middle of the sill, and before and behind it (m).
const BESIDE_M: f32 = 1.2;
const STEPS_OUT_M: [f32; 2] = [1.2, 2.4];
/// Ground this much higher or lower over such a step is no landing (m).
const LEVEL_M: f32 = 0.7;
/// How the ground round a grave is searched: the stride (m) and how many places at most. Short
/// enough first for the narrowest passage, then out over a hillside, or from the water in long
/// strides to a shore up to some 250 m away. More places would hold a frame up (measured
/// in a test build: half a millisecond mostly, 45 ms on the open sea, 90 ms in the Underways' lake).
type Search = (f32, usize);
const NEAR: Search = (1.5, 400);
const WIDE: Search = (6.0, 400);
const AFLOAT: Search = (24.0, 500);
/// Ground may rise or fall so much over a stride of a search.
const STEEP: f32 = 0.8;

/// The town and the station of a public keeper lie on one landmass, and what they open leads
/// from it to another.
type Crossing = (usize, usize);

impl Host {
    fn public_station(
        &self,
        np: &Person,
        network: TravelNetwork,
    ) -> Result<&TravelNode, String> {
        let id = np.station().ok_or_else(|| format!("{} has no station", np.id))?;
        self.node(network, id)
            .ok()
            .filter(|node| !node.broken)
            .ok_or_else(|| format!("{} needs a working station on this network at {id}", np.id))
    }

    /// Check the keepers' posts against this map before any town is streamed, and that every
    /// inhabited island has a public way there and back.
    pub fn validate_keepers(&self) -> Result<(), String> {
        let book = self.quests().ok_or("missing quest book")?;
        let mut crossings = Vec::new();
        let mut occupied = BTreeSet::new();
        for np in &book.file.people {
            let Some(post) = &np.gate else { continue };
            let gate = (self.rules.service(np.serves.as_deref().unwrap_or_default()).ok())
                .and_then(|s| s.gate.as_ref())
                .ok_or_else(|| format!("no gate for {}", np.id))?;
            let home = self.public_station(np, gate.network)?;
            if !occupied.insert(&home.id) {
                return Err(format!("duplicate public keeper at {}", home.id));
            }
            let from = self.keepers_land(np, home)?;
            let Some(to) = &post.to else { continue };
            let node = (self.node(gate.network, to))
                .map_err(|_| format!("{} cannot serve {to} on this map and network", np.id))?;
            if let (Some(map), Some(from), false) = (&self.world_map, from, node.broken) {
                let to = map.landmass(node.at).ok_or_else(|| format!("{} lands at sea", node.id))?;
                crossings.push((from, to));
            }
        }
        self.every_island_is_reached(crossings)
    }

    /// The landmass a keeper's town and station share (`None` without a map).
    fn keepers_land(&self, np: &Person, home: &TravelNode) -> Result<Option<usize>, String> {
        let Some(map) = &self.world_map else { return Ok(None) };
        let from = (map.places.iter())
            .find(|p| p.id == np.town && p.kind == "settlement")
            .and_then(|p| map.landmass(p.at))
            .ok_or_else(|| format!("{} needs a town on land", np.id))?;
        let [x, z, _] =
            crate::townsfolk::station_spot(np, map).ok_or_else(|| format!("missing station {}", home.id))?;
        let kind = home.network.place_kind();
        let there = |p: &solvane_areas::world::Place| p.id == home.id && p.at == home.at && Some(p.kind.as_str()) == kind;
        if !map.places.iter().any(there)
            || map.landmass(home.at) != Some(from)
            || map.landmass([x as f32, z as f32]) != Some(from)
        {
            return Err(format!("{} needs a station on the land of {}", np.id, np.town));
        }
        Ok(Some(from))
    }

    /// The gates of the Circle of Nations, which lead both ways, and the keepers' `crossings`.
    /// Intermediate islands can relay a journey.
    fn every_island_is_reached(&self, mut crossings: Vec<Crossing>) -> Result<(), String> {
        let Some(map) = &self.world_map else { return Ok(()) };
        let gates: Vec<_> = solvane_areas::embassies::markers(map).collect();
        for hub in gates.iter().filter(|s| s.hub) {
            for city in gates.iter().filter(|s| !s.hub && s.city == hub.city) {
                let land = |s: &solvane_areas::embassies::Station| {
                    map.landmass(s.at()).ok_or_else(|| format!("the gate of {} stands at sea", s.city))
                };
                let (a, b) = (land(hub)?, land(city)?);
                crossings.extend([(a, b), (b, a)]);
            }
        }
        for reverse in [false, true] {
            let mut reached = BTreeSet::from([0]);
            loop {
                let before = reached.len();
                for &(a, b) in &crossings {
                    let (from, to) = if reverse { (b, a) } else { (a, b) };
                    if reached.contains(&from) {
                        reached.insert(to);
                    }
                }
                if reached.len() == before {
                    break;
                }
            }
            for place in map.places.iter().filter(|p| p.kind == "settlement") {
                if !map.landmass(place.at).is_some_and(|id| reached.contains(&id)) {
                    let direction = if reverse { "from" } else { "to" };
                    return Err(format!("no public route {direction} the land of {}", place.id));
                }
            }
        }
        Ok(())
    }

    fn keeper_end(&self, at: [f32; 3], yaw: f32) -> Result<DoorEnd, String> {
        let mut near = ahead(at, yaw);
        near.at[1] = self.fixture_floor(near.at);
        if !solvane_rules::fight::same_floor(at, near.at) || !self.fixture_clear(at, near.at) {
            return Err("The opening is obstructed".into());
        }
        Ok(near)
    }

    /// What the keeper `np` offers `who` now, at `at`. Nothing for people who keep no gate.
    pub(in crate::host) fn gate_offers(
        &self,
        who: PlayerId,
        np: &Person,
        kind: &ServiceKind,
        at: [f32; 3],
    ) -> Result<Vec<DeskOffer>, String> {
        let Some(gate) = &kind.gate else { return Ok(vec![]) };
        let post = np.gate.as_ref().ok_or("No gate")?;
        self.public_station(np, gate.network)?;
        if let Some(map) = &self.world_map {
            let [x, z, _] = crate::townsfolk::station_spot(np, map).ok_or("No station")?;
            if flat::dist(at, [x as f32, z as f32]) > 0.1 {
                return Err("The keeper is away from the station".into());
            }
        }
        let p = &self.players[&who];
        let unit = self.fight.unit(p.unit);
        if !unit.alive()
            || !p.feet.iter().chain(at.iter()).all(|v| v.is_finite())
            || !self.fixture_clear(p.feet, at)
        {
            return Err("You cannot reach this gate".into());
        }
        let near = self.keeper_end(at, post.yaw_deg)?;
        let held = if unit.engaged() || unit.casting() {
            Some("Finish fighting or casting first")
        } else if self.doorway_near(near.at, DOOR_AHEAD_M) {
            Some("A gate is already open")
        } else {
            None
        };
        let mut offers = Vec::new();
        for &offer in &kind.offers {
            offers.extend(match offer {
                Offer::GraveGate => Some(self.grave_offer(who, np, gate, held)),
                Offer::SettleGate => self.settle_offer(who, np),
                Offer::Passage => match &post.to {
                    Some(to) => Some(self.passage_offer(who, self.node(gate.network, to).map_err(Refused::message)?, held)),
                    None => None,
                },
                _ => None,
            });
        }
        Ok(offers)
    }

    fn doorway_near(&self, at: [f32; 3], within: f32) -> bool {
        (self.doorways().iter()).any(|d| [d.near, d.far].iter().any(|end| interaction_distance(end.at, at) < within))
    }

    fn grave_offer(&self, who: PlayerId, np: &Person, gate: &PublicGate, held: Option<&str>) -> DeskOffer {
        let p = &self.players[&who];
        let not_now = match &p.kit.gravestone {
            None => Some("You have no gravestone"),
            Some(_) if p.kit.gate_debts.contains_key(&np.id) => Some("Pay what you owe first"),
            Some(s) if interaction_distance(p.feet, s.feet) <= GRAVE_HERE_M => Some("Your grave is just over there"),
            Some(_) => held,
        };
        DeskOffer {
            offer: Offer::GraveGate,
            price: gate.grave_copper,
            from_stone: 0,
            on_credit: gate.grave_copper > p.inventory.coin(),
            to: None,
            not_now: not_now.map(str::to_owned),
        }
    }

    /// Only for who owes this keeper something.
    fn settle_offer(&self, who: PlayerId, np: &Person) -> Option<DeskOffer> {
        let p = &self.players[&who];
        let owed = *p.kit.gate_debts.get(&np.id)?;
        Some(DeskOffer {
            offer: Offer::SettleGate,
            price: owed,
            from_stone: 0,
            on_credit: false,
            to: None,
            not_now: (owed > p.inventory.coin()).then(|| "You cannot pay it yet".to_string()),
        })
    }

    fn passage_offer(&self, who: PlayerId, node: &TravelNode, held: Option<&str>) -> DeskOffer {
        let open = |d: &Doorway| d.until.is_some() && d.to.as_ref() == Some(&node.id);
        let not_now = match self.destination(who, node, Access::Keeper) {
            Err(why) => Some(why.message()),
            _ if self.doorways().iter().any(open) => Some("A gate is already open"),
            _ => held,
        };
        DeskOffer {
            offer: Offer::Passage,
            price: 0,
            from_stone: 0,
            on_credit: false,
            to: Some(node.name.clone()),
            not_now: not_now.map(str::to_owned),
        }
    }

    /// Carries out what a keeper offers. The asker never supplies a network, yaw, duration or
    /// coordinates, and every check that can fail comes before the coin changes hands.
    pub(in crate::host) fn serve_gate(&mut self, who: PlayerId, desk: &Desk, o: &DeskOffer) -> Result<(), String> {
        if self.is_mirror() {
            return Err("Only the host can open a gate".into());
        }
        let book = self.quests().ok_or("No keeper")?.clone();
        let np = book.person(&desk.person).ok_or("No keeper")?;
        let gate = (self.rules.service(np.serves.as_deref().unwrap_or_default()).ok())
            .and_then(|s| s.gate.as_ref())
            .ok_or("No gate")?;
        let post = np.gate.as_ref().ok_or("No gate")?;
        let door = match o.offer {
            Offer::GraveGate => Some((self.grave_end(who)?, DoorLook::Ley, TO_GRAVE.to_string())),
            Offer::Passage => {
                let node = self.node(gate.network, post.to.as_deref().ok_or("No such route")?).map_err(Refused::message)?;
                Some((node_end(node), DoorLook::of(node.network), node.id.clone()))
            }
            _ => None,
        };
        let near = match door {
            Some(_) => Some(self.keeper_end(self.quest_person(&np.id).ok_or("No keeper")?, post.yaw_deg)?),
            None => None,
        };
        let p = self.players.get_mut(&who).ok_or(Refused::UnknownPlayer.message())?;
        if o.on_credit {
            p.kit.gate_debts.insert(np.id.clone(), o.price);
        } else {
            (p.inventory.apply(self.rules, ItemOp::Pay(o.price))).map_err(|_| "You cannot pay for it")?;
        }
        if o.offer == Offer::SettleGate {
            p.kit.gate_debts.remove(&np.id);
        }
        if let (Some((far, look, to)), Some(near)) = (door, near) {
            let until = Some(self.time_s() + gate.open_s);
            self.register_door(Doorway { id: 0, near_up: upward(), look, near, far, by: Some(who), to: Some(to), until, size: None });
        }
        let (paid, owed) = if o.on_credit { (0, o.price) } else { (o.price, 0) };
        let person = desk.person.clone();
        self.emit(Event::Served { who, person, offer: o.offer, paid, owed, morning: false });
        Ok(())
    }

    /// Where the gate to `who`'s grave comes out: at the stone, or on the nearest firm ground
    /// one could have walked, climbed or swum to from there. Never through a wall or a shut door:
    /// who died before one does not come out behind it.
    fn grave_end(&self, who: PlayerId) -> Result<DoorEnd, String> {
        let stone = (self.players.get(&who)).and_then(|p| p.kit.gravestone.as_ref()).ok_or("You have no gravestone")?.feet;
        let from = self.resting(stone);
        self.landing_beside(from)
            .or_else(|| self.landing_from(from, NEAR))
            .or_else(|| self.landing_from(from, if self.dry(from) { WIDE } else { AFLOAT }))
            .ok_or_else(|| "There is no firm ground near your grave. A grave-keeper can bring the stone to you".into())
    }

    /// Right at the stone, letting walkers out towards it.
    fn landing_beside(&self, stone: [f32; 3]) -> Option<DoorEnd> {
        ROUND.iter().find_map(|&turn| {
            let at = self.step(stone, flat::ahead(stone, turn, STONE_AHEAD_M))?;
            self.doorway_at(stone, at, turn + 180.0)
        })
    }

    /// Spreads out from the stone, nearest first, until a doorway finds room.
    fn landing_from(&self, stone: [f32; 3], (stride, most): Search) -> Option<DoorEnd> {
        // Each cell and storey is asked once.
        let cell = |[x, y, z]: [f32; 3]| {
            [(x - stone[0]) / stride, y / 3.0, (z - stone[2]) / stride].map(|v| v.round() as i32)
        };
        let mut seen = HashSet::from([cell(stone)]);
        let mut next = VecDeque::from([stone]);
        while let Some(here) = next.pop_front() {
            for (i, j) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)] {
                let to = self.resting([here[0] + i as f32 * stride, here[1], here[2] + j as f32 * stride]);
                if seen.len() >= most || !seen.insert(cell(to)) || !self.leads(here, to, stride) {
                    continue;
                }
                if let Some(end) = self.doorway_at(stone, to, flat::yaw_to(to, stone)) {
                    return Some(end);
                }
                next.push_back(to);
            }
        }
        None
    }

    /// `at` with the height a body rests at there: the floor under it, or afloat.
    fn resting(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        [x, self.fixture_depths([x, y, z]).float, z]
    }

    fn dry(&self, at: [f32; 3]) -> bool {
        !self.fixture_depths(at).afloat()
    }

    /// Whether one gets from `from` to `to`, `m` away: no wall, no shut door and no drop between.
    fn leads(&self, from: [f32; 3], to: [f32; 3], m: f32) -> bool {
        (same_floor(from, to) || (to[1] - from[1]).abs() <= m * STEEP)
            && self.fixture_clear(from, to)
            && !self.into_gate(from, to)
    }

    /// The place `to` as one gets there in a step from `from`, if one does.
    fn step(&self, from: [f32; 3], to: [f32; 3]) -> Option<[f32; 3]> {
        let to = self.resting(to);
        self.leads(from, to, 0.0).then_some(to)
    }

    /// Dry ground without lava or a hazard.
    fn firm(&self, at: [f32; 3]) -> bool {
        self.dry(at) && !self.harmful(at)
    }

    /// A doorway at `at` that lets out towards `yaw`, or as near to it as there is room: firm and
    /// level under its sill and for the first steps out of both its faces, clear of the stone and
    /// of other doorways.
    fn doorway_at(&self, stone: [f32; 3], at: [f32; 3], yaw: f32) -> Option<DoorEnd> {
        if interaction_distance(stone, at) < APART_M || !self.firm(at) || self.doorway_near(at, APART_M) {
            return None;
        }
        let level = |yaw: f32, m: f32| {
            self.step(at, flat::ahead(at, yaw, m)).is_some_and(|p| (p[1] - at[1]).abs() <= LEVEL_M && self.firm(p))
        };
        (ROUND.iter())
            .map(|turn| (yaw + turn).rem_euclid(360.0))
            .find(|out| {
                [90.0, -90.0].iter().all(|side| level(out + side, BESIDE_M))
                    && [0.0, 180.0].iter().all(|face| STEPS_OUT_M.iter().all(|m| level(out + face, *m)))
            })
            .map(|yaw_deg| DoorEnd { at, yaw_deg })
    }
}

#[cfg(test)]
#[path = "host_keepers/tests.rs"]
mod tests;
