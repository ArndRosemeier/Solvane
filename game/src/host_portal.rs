//! Portals on the host: travel nodes (Way-Spires, Star-Circles), attuning
//! them by touch, and the doorways the portal spells open.
//!
//! The fight only casts a portal ability (its `portal` effect does nothing
//! there). The host remembers where the caster asked to go, says so when the
//! cast starts (so Engine loads the far side during the cast), opens a
//! doorway in front of the caster when the cast lands and closes it after
//! `open_s`. Walking through a spell is Engine's (`World::travel`): the player's new
//! feet come back in the next motion report like any other move.
//!
//! Embassy thresholds are view-only in Engine. The host checks the step
//! and orders the landing through the usual PutAt path (host_embassy.rs).
//!
//! The doorway itself is a [`Doorway`]: the same piece can stand in the
//! world for good (a dungeon entrance), with no spell behind it.

use super::{Event, Host, Refused};
use crate::intent::PlayerId;
use serde::{Deserialize, Serialize};
use solvane_base::flat;
use solvane_rules::data::TravelNetwork;
use solvane_rules::fight::FightEvent;

/// Touching a node attunes it: feet within this of its middle (metres).
pub const ATTUNE_M: f32 = 9.0;
/// A portal opens this far in front of its caster (metres, to the opening).
pub const DOOR_AHEAD_M: f32 = 3.2;
/// A node this near counts as "here": no portal to it.
pub const HERE_M: f32 = 150.0;
/// The same for the GM gate's destinations, which lie closer together (a
/// town's market and its inn): only the spot one stands on is "here".
pub const GATE_HERE_M: f32 = 12.0;
/// The id of a GM gate destination as a travel node (`gate:<id>`), so a
/// destination named like a Way-Spire is not taken for the spire.
pub fn gate_node_id(destination: &str) -> String {
    format!("gate:{destination}")
}

/// How near a node counts as "here" for its network.
fn here_m(network: TravelNetwork) -> f32 {
    match network {
        TravelNetwork::Destinations => GATE_HERE_M,
        _ => HERE_M,
    }
}

/// A Way-Spire or Star-Circle of the map.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TravelNode {
    /// The map place id (`west_way_spire`).
    pub id: String,
    pub name: String,
    pub network: TravelNetwork,
    /// Its middle, x and z.
    pub at: [f32; 2],
    /// Where its arrival doorway stands (the middle of its sill, on the
    /// ground) and which way the doorway faces: towards the node, so the
    /// caster sees the node through the portal and walks out towards it.
    pub door: [f32; 3],
    pub door_yaw: f32,
    /// Broken nodes (world.json `broken`) fail every portal aimed at them.
    pub broken: bool,
}

/// One end of a doorway: where its sill middle stands and which way the
/// opening faces (Engine yaw: 0 faces +Z). You look and walk into the
/// front; you come out of the other end's front.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct DoorEnd {
    pub at: [f32; 3],
    pub yaw_deg: f32,
}

/// What a doorway looks like (its rim, light and sound): data in
/// `data/looks/portals.json`, by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DoorLook {
    /// A wizard's: a ring of silver-cobalt ley lattice.
    Ley,
    /// A druid's: a ring of living silver roots.
    Grove,
    /// A dungeon's mouth: no rim and no glow, only the way in (the rock
    /// round it is the mouth).
    Cave,
    /// Standing, front-facing and host-crossed. Its gatehouse supplies the rim.
    Embassy,
}

impl DoorLook {
    pub fn of(network: TravelNetwork) -> Self {
        match network {
            // The GM gate opens the wizard's doorway.
            TravelNetwork::WaySpires | TravelNetwork::Destinations => DoorLook::Ley,
            TravelNetwork::StarCircles => DoorLook::Grove,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            DoorLook::Ley => "ley",
            DoorLook::Grove => "grove",
            DoorLook::Cave => "cave",
            DoorLook::Embassy => "embassy",
        }
    }
}

/// A temporary spell opening, a permanent embassy gate, or a dungeon mouth.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Doorway {
    pub id: u32,
    pub look: DoorLook,
    /// The near end (in front of the caster) and the far end.
    pub near: DoorEnd,
    pub far: DoorEnd,
    /// The caster or the player paying a keeper for this opening.
    pub by: Option<PlayerId>,
    /// Destination node for a spell or city key for an embassy pair.
    pub to: Option<String>,
    /// Host time it closes (`None`: never).
    pub until: Option<f32>,
    /// The opening's width and height (metres), if not the doorway size of
    /// `looks/portals.json` (a dungeon mouth's).
    #[serde(default)]
    pub size: Option<[f32; 2]>,
}

/// Where a player asked a portal to go, until the cast ends.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PortalAim {
    pub ability: String,
    pub node: String,
}

/// Mutate only via Host::set_travel_nodes, register_door, portal_tick and guest replication.
#[derive(Default)]
pub(super) struct Registry {
    nodes: Vec<TravelNode>,
    live: Vec<Doorway>,
    last: u32,
    // Mutate only via Host::embassy_step and Host::portal_tick.
    returning: std::collections::BTreeMap<PlayerId, f32>,
    /// Mutate only via Host::install_pictures.
    pictures: Vec<dungeonometer::PictureGate>,
}

#[path = "host_dungeonometer.rs"]
pub mod dungeonometer;
#[path = "host_embassy.rs"]
mod embassy;

/// A desk preview. Buying always rebuilds it on the host.
#[derive(Clone, Debug, PartialEq)]
pub struct Passage {
    pub to: String,
    pub name: String,
    pub price: u64,
    pub open_s: f32,
    pub not_now: Option<String>,
}

/// The only two ways to authorize a temporary gate. No client-supplied endpoints.
enum Access {
    Spell,
    Keeper,
}

impl Host {
    /// Install physical nodes before adding GM destinations. Reject ambiguous ids.
    pub fn set_travel_nodes(&mut self, nodes: Vec<TravelNode>) -> Result<(), String> {
        let mut ids = std::collections::BTreeSet::new();
        for n in &nodes {
            if n.network.place_kind().is_none()
                || n.id.trim().is_empty()
                || n.id.starts_with("gate:")
                || !ids.insert(&n.id)
                || !n.door_yaw.is_finite()
                || !n.at.iter().chain(n.door.iter()).all(|x| x.is_finite())
            {
                return Err(format!("invalid or duplicate travel node {}", n.id));
            }
        }
        self.portals.nodes = nodes;
        Ok(())
    }

    pub fn travel_nodes(&self) -> &[TravelNode] {
        &self.portals.nodes
    }

    /// The incremental GM resolver cannot replace a physical station.
    pub fn add_travel_node(&mut self, node: TravelNode) {
        if node.network != TravelNetwork::Destinations || !node.id.starts_with("gate:") {
            return;
        }
        match self.portals.nodes.iter_mut().find(|n| n.id == node.id) {
            Some(n) => *n = node,
            None => self.portals.nodes.push(node),
        }
    }

    pub fn doorways(&self) -> &[Doorway] {
        &self.portals.live
    }

    pub(super) fn mirror_door(&mut self, id: u32, door: Option<&Doorway>) {
        assert!(self.is_mirror());
        self.portals.live.retain(|d| d.id != id);
        if let Some(d) = door {
            self.portals.live.push(d.clone());
        }
    }

    fn register_door(&mut self, mut door: Doorway) -> u32 {
        self.portals.last += 1;
        door.id = self.portals.last;
        let id = door.id;
        self.portals.live.push(door.clone());
        self.emit(Event::DoorOpened(door));
        id
    }

    /// Standing dungeon mouths have no destination node or deadline.
    pub fn add_gate(&mut self, near: DoorEnd, far: DoorEnd, size: [f32; 2]) -> u32 {
        self.register_door(Doorway {
            id: 0,
            look: DoorLook::Cave,
            near,
            far,
            by: None,
            to: None,
            until: None,
            size: Some(size),
        })
    }

    fn open_timed(&mut self, who: PlayerId, near: DoorEnd, node: &TravelNode, seconds: f32) {
        self.register_door(Doorway {
            id: 0,
            look: DoorLook::of(node.network),
            near,
            far: node_end(node),
            by: Some(who),
            to: Some(node.id.clone()),
            until: Some(self.time_s() + seconds),
            size: None,
        });
    }

    fn node(&self, network: TravelNetwork, to: &str) -> Result<&TravelNode, Refused> {
        self.travel_nodes()
            .iter()
            .find(|n| n.id == to && n.network == network)
            .ok_or(Refused::UnknownPlace)
    }

    fn destination(&self, who: PlayerId, n: &TravelNode, via: Access) -> Result<(), Refused> {
        let network = n.network;
        let p = self.players.get(&who).ok_or(Refused::UnknownPlayer)?;
        match via {
            Access::Keeper if network.place_kind().is_none() => return Err(Refused::UnknownPlace),
            Access::Spell
                if network != TravelNetwork::Destinations && !p.kit.attuned.contains(&n.id) =>
            {
                return Err(Refused::NotAttuned)
            }
            _ => {}
        }
        if n.broken {
            return Err(Refused::NodeBroken);
        }
        if flat::dist(p.feet, [n.at[0], 0.0, n.at[1]]) <= here_m(network) {
            return Err(Refused::AlreadyThere);
        }
        Ok(())
    }

    pub fn portal_choices(&self, who: PlayerId, ability: &str) -> Vec<&TravelNode> {
        let Some(p) = self.players.get(&who) else {
            return vec![];
        };
        let Some(fx) = self
            .fight
            .unit(p.unit)
            .ability(ability)
            .and_then(|a| a.effects.portal.as_ref())
        else {
            return vec![];
        };
        self.travel_nodes()
            .iter()
            .filter(|n| n.network == fx.network && self.destination(who, n, Access::Spell).is_ok())
            .collect()
    }

    pub(super) fn check_portal(
        &self,
        who: PlayerId,
        network: TravelNetwork,
        to: &str,
    ) -> Result<(), Refused> {
        self.destination(who, self.node(network, to)?, Access::Spell)
    }

    fn public_station(
        &self,
        np: &solvane_rules::quests::Person,
        network: TravelNetwork,
    ) -> Result<&TravelNode, String> {
        let id = np
            .station()
            .ok_or_else(|| format!("{} has no station", np.id))?;
        self.node(network, id)
            .ok()
            .filter(|node| !node.broken)
            .ok_or_else(|| format!("{} needs a working station on this network at {id}", np.id))
    }

    /// Check the operator's list against this map before any town is streamed.
    pub fn validate_passages(&self) -> Result<(), String> {
        let book = self.quests().ok_or("missing quest book")?;
        let mut crossings = Vec::new();
        let mut occupied = std::collections::BTreeSet::new();
        for np in &book.file.people {
            if let Some(list) = &np.passages {
                let gate = self
                    .rules
                    .service(np.serves.as_deref().unwrap_or_default())
                    .ok()
                    .and_then(|s| s.gate.as_ref())
                    .ok_or_else(|| format!("no gate for {}", np.id))?;
                let home = self.public_station(np, gate.network)?;
                if !occupied.insert(&home.id) {
                    return Err(format!("duplicate public keeper at {}", home.id));
                }
                let origin = if let Some(map) = &self.world_map {
                    let from = map
                        .places
                        .iter()
                        .find(|p| p.id == np.town && p.kind == "settlement")
                        .and_then(|p| map.landmass(p.at))
                        .ok_or_else(|| format!("{} needs a town on land", np.id))?;
                    let kind = gate.network.place_kind();
                    let [x, z, _] = crate::townsfolk::station_spot(np, map)
                        .ok_or_else(|| format!("missing station {}", home.id))?;
                    if !map.places.iter().any(|p| {
                        p.id == home.id && p.at == home.at && Some(p.kind.as_str()) == kind
                    }) || map.landmass(home.at) != Some(from)
                        || map.landmass([x as f32, z as f32]) != Some(from)
                    {
                        return Err(format!(
                            "{} needs a station on the land of {}",
                            np.id, np.town
                        ));
                    }
                    Some((map, from))
                } else {
                    None
                };
                for fare in &list.fares {
                    let node = self.node(gate.network, &fare.to).map_err(|_| {
                        format!("{} cannot serve {} on this map and network", np.id, fare.to)
                    })?;
                    if let Some((map, from)) = origin.filter(|_| !node.broken) {
                        let to = map
                            .landmass(node.at)
                            .ok_or_else(|| format!("{} lands at sea", node.id))?;
                        crossings.push((from, to));
                    }
                }
            }
        }
        // Check both directions separately. Intermediate islands can relay a journey.
        if let Some(map) = &self.world_map {
            for reverse in [false, true] {
                let mut reached = std::collections::BTreeSet::from([0]);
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
                    if !map
                        .landmass(place.at)
                        .is_some_and(|id| reached.contains(&id))
                    {
                        let direction = if reverse { "from" } else { "to" };
                        return Err(format!(
                            "no public route {direction} the land of {}",
                            place.id
                        ));
                    }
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

    pub(super) fn passage_quotes(
        &self,
        who: PlayerId,
        np: &solvane_rules::quests::Person,
        kind: &solvane_rules::services::ServiceKind,
        at: [f32; 3],
        modifier: f32,
    ) -> Result<Vec<Passage>, String> {
        let Some(gate) = &kind.gate else {
            return Ok(vec![]);
        };
        let list = np.passages.as_ref().ok_or("No public routes")?;
        self.public_station(np, gate.network)?;
        if let Some(map) = &self.world_map {
            let [x, z, _] = crate::townsfolk::station_spot(np, map).ok_or("No station")?;
            if (at[0] - x as f32).hypot(at[2] - z as f32) > 0.1 {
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
        let near = self.keeper_end(at, list.yaw_deg)?;
        let busy = self.doorways().iter().any(|d| {
            [d.near, d.far]
                .iter()
                .any(|end| super::interaction_distance(end.at, near.at) < DOOR_AHEAD_M)
        });
        list.fares
            .iter()
            .map(|fare| {
                let node = self
                    .node(gate.network, &fare.to)
                    .map_err(Refused::message)?;
                let price = if fare.sponsored {
                    0
                } else {
                    self.rules.buy_price(u64::from(fare.copper), 1, modifier)
                };
                let not_now = match self.destination(who, node, Access::Keeper) {
                    Err(why) => Some(why.message()),
                    _ if unit.engaged() || unit.casting() => {
                        Some("Finish fighting or casting first")
                    }
                    _ if busy
                        || self
                            .doorways()
                            .iter()
                            .any(|d| d.until.is_some() && d.to.as_ref() == Some(&fare.to)) =>
                    {
                        Some("A gate is already open")
                    }
                    _ if price > p.inventory.coin() => Some("You cannot pay for it"),
                    _ => None,
                };
                Ok(Passage {
                    to: fare.to.clone(),
                    name: node.name.clone(),
                    price,
                    open_s: gate.open_s,
                    not_now: not_now.map(str::to_owned),
                })
            })
            .collect()
    }

    /// One public opening per fare. The payer never supplies a network, yaw, duration or coordinates.
    pub(super) fn open_passage(
        &mut self,
        who: PlayerId,
        person: &str,
        to: &str,
        price: u64,
    ) -> Result<(), String> {
        if self.is_mirror() {
            return Err("Only the host can open a gate".into());
        }
        let desk = self.desk(who, person)?;
        let quote = desk
            .passages
            .into_iter()
            .find(|p| p.to == to)
            .ok_or("No such route")?;
        if let Some(why) = quote.not_now {
            return Err(why);
        }
        if price != quote.price {
            return Err("The fare has changed".into());
        }
        let np = self
            .quests()
            .and_then(|b| b.person(person))
            .ok_or("No keeper")?;
        let yaw = np.passages.as_ref().ok_or("No public routes")?.yaw_deg;
        let near = self.keeper_end(self.quest_person(person).ok_or("No keeper")?, yaw)?;
        let node = self
            .travel_nodes()
            .iter()
            .find(|n| n.id == to)
            .ok_or("No destination")?
            .clone();
        // All fallible checks precede payment. Registration and event delivery are infallible.
        self.players
            .get_mut(&who)
            .unwrap()
            .inventory
            .apply(
                self.rules,
                solvane_rules::inventory::ItemOp::Pay(quote.price),
            )
            .map_err(|_| "You cannot pay for it")?;
        self.open_timed(who, near, &node, quote.open_s);
        Ok(())
    }

    /// The fight's casts of portal spells: channel, open or fizzle.
    pub(super) fn portal_fight_event(&mut self, e: &FightEvent) {
        let (unit, ability) = match e {
            FightEvent::CastStarted { unit, ability, .. }
            | FightEvent::Used { unit, ability, .. } => (*unit, ability.as_str()),
            FightEvent::CastStopped { unit, .. } | FightEvent::Interrupted { unit, .. } => {
                (*unit, "")
            }
            _ => return,
        };
        let Some((who, aim)) = self
            .players
            .iter()
            .find(|(_, p)| p.unit == unit)
            .and_then(|(w, p)| p.portal.clone().map(|a| (*w, a)))
        else {
            return;
        };
        if !ability.is_empty() && ability != aim.ability {
            return;
        }
        let Some(node) = self
            .travel_nodes()
            .iter()
            .find(|n| n.id == aim.node)
            .cloned()
        else {
            return;
        };
        match e {
            FightEvent::CastStarted { .. } => {
                self.emit(Event::PortalChannel {
                    who,
                    to: node.id.clone(),
                    far: node_end(&node),
                });
            }
            FightEvent::Used { .. } => {
                let p = &self.players[&who];
                let fx = self
                    .fight
                    .unit(unit)
                    .ability(&aim.ability)
                    .and_then(|a| a.effects.portal.clone())
                    .expect("aimed at a portal ability");
                let near = ahead(p.feet, p.yaw_deg);
                self.players.get_mut(&who).expect("found above").portal = None;
                self.open_timed(who, near, &node, fx.open_s);
            }
            _ => {
                self.players.get_mut(&who).expect("found above").portal = None;
                self.emit(Event::PortalFizzled { who });
            }
        }
    }

    /// Every doorway open for a time closes now (the ability sweep's bench).
    pub(super) fn shut_timed_doors(&mut self) {
        let shut: Vec<u32> = (self.portals.live.iter())
            .filter(|d| d.until.is_some())
            .map(|d| d.id)
            .collect();
        for id in shut {
            self.shut_door(id);
        }
    }

    fn shut_door(&mut self, id: u32) {
        self.portals.live.retain(|d| d.id != id);
        self.emit(Event::DoorClosed { id });
    }

    /// Doorways whose time is up close; players touching a node attune it.
    pub(super) fn portal_tick(&mut self, now: f32) {
        self.portals.returning.retain(|_, until| now < *until);
        let shut: Vec<u32> = self
            .doorways()
            .iter()
            .filter(|d| d.until.is_some_and(|t| now >= t))
            .map(|d| d.id)
            .collect();
        for id in shut {
            self.shut_door(id);
        }
        let mut touched = vec![];
        for (who, p) in &self.players {
            // (A GM gate destination is a spot, not a monument to touch.)
            for n in
                (self.portals.nodes.iter()).filter(|n| n.network != TravelNetwork::Destinations)
            {
                if !p.kit.attuned.contains(&n.id)
                    && flat::dist(p.feet, [n.at[0], 0.0, n.at[1]]) <= ATTUNE_M
                {
                    touched.push((*who, n.id.clone()));
                }
            }
        }
        for (who, node) in touched {
            if let Some(p) = self.players.get_mut(&who) {
                p.kit.attuned.insert(node.clone());
            }
            self.emit(Event::Attuned { who, node });
        }
    }
}

/// The home stone (`world.json` bind.home_stone): every character carries
/// one in its own inventory slot. Used, it opens a doorway from in front of
/// its bearer to their bind point for `open_s`, then rests `rest_s`.
impl Host {
    /// Seconds `who`'s home stone still rests (0: ready).
    pub fn home_stone_rest(&self, who: PlayerId) -> f32 {
        self.players
            .get(&who)
            .map_or(0.0, |p| (p.kit.home_stone_ready_s - self.time_s()).max(0.0))
    }

    /// Alive, at peace and standing: whoever holds a doorway open must be.
    fn free_to_open(&self, who: PlayerId) -> Result<(), String> {
        let p = self
            .players
            .get(&who)
            .ok_or(Refused::UnknownPlayer.message())?;
        let unit = self.fight.unit(p.unit);
        if p.dead_since.is_some() || !unit.alive() {
            return Err(Refused::Dead.message().into());
        }
        if unit.engaged() || unit.casting() {
            return Err("Finish fighting or casting first".into());
        }
        if !p.grounded || p.swim.swimming || p.climb.climbing {
            return Err("You need firm ground under your feet".into());
        }
        Ok(())
    }

    /// Opens `who`'s doorway home, or says why not. Every check comes first.
    pub(super) fn use_home_stone(&mut self, who: PlayerId) -> Result<(), String> {
        if self.is_mirror() {
            return Err("Only the host can open a doorway".into());
        }
        let stone = self.rules.world.bind.home_stone.clone();
        let p = self
            .players
            .get(&who)
            .ok_or(Refused::UnknownPlayer.message())?;
        if !p.inventory.has_home_stone() {
            return Err("You have no home stone".into());
        }
        let rest = self.home_stone_rest(who);
        if rest > 0.0 {
            return Err(format!(
                "Your home stone is still resting ({})",
                rest_text(rest)
            ));
        }
        self.free_to_open(who)?;
        if flat::dist(p.feet, p.home) <= stone.here_m {
            return Err("You are already at your bind point".into());
        }
        let (feet, yaw, home) = (p.feet, p.yaw_deg, p.home);
        let mut near = ahead(feet, yaw);
        near.at[1] = self.fixture_floor(near.at);
        if !solvane_rules::fight::same_floor(feet, near.at) || !self.fixture_clear(feet, near.at) {
            return Err("There is no room for a doorway here".into());
        }
        let far = self.home_end(home, yaw);
        self.register_door(Doorway {
            id: 0,
            look: DoorLook::Ley,
            near,
            far,
            by: Some(who),
            to: None,
            until: Some(self.time_s() + stone.open_s),
            size: None,
        });
        let ready = self.time_s() + stone.rest_s;
        self.players
            .get_mut(&who)
            .expect("checked above")
            .kit
            .home_stone_ready_s = ready;
        Ok(())
    }

    /// The far end at the bind point: the doorway stands on it and lets its
    /// walkers out the way they faced, or the nearest turn of that with room.
    fn home_end(&self, home: [f32; 3], yaw: f32) -> DoorEnd {
        const TURNS: [f32; 8] = [0.0, 45.0, -45.0, 90.0, -90.0, 135.0, -135.0, 180.0];
        TURNS
            .iter()
            .map(|t| (yaw + t).rem_euclid(360.0))
            .find(|y| {
                let mut out = ahead(home, *y);
                out.at[1] = self.fixture_floor(out.at);
                solvane_rules::fight::same_floor(home, out.at) && self.fixture_clear(home, out.at)
            })
            .map_or(
                DoorEnd {
                    at: home,
                    yaw_deg: yaw.rem_euclid(360.0),
                },
                |y| DoorEnd {
                    at: home,
                    yaw_deg: y,
                },
            )
    }

    /// A character made before the home stone gets one as it joins.
    pub(super) fn give_home_stone(&mut self, who: PlayerId) {
        let given = self
            .players
            .get_mut(&who)
            .is_some_and(|p| p.inventory.grant_home_stone());
        if given {
            self.emit(Event::HomeStoneGiven { who });
        }
    }
}

/// "29:41" for a rest in seconds (rounded up).
pub fn rest_text(seconds: f32) -> String {
    let s = seconds.max(0.0).ceil() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

fn node_end(n: &TravelNode) -> DoorEnd {
    DoorEnd {
        at: n.door,
        yaw_deg: n.door_yaw,
    }
}

fn ahead(feet: [f32; 3], yaw_deg: f32) -> DoorEnd {
    DoorEnd {
        at: flat::ahead(feet, yaw_deg, DOOR_AHEAD_M),
        yaw_deg: (yaw_deg + 180.0).rem_euclid(360.0),
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Event, Kit, OpenGround};
    use super::*;
    use crate::intent::{Cheat, Intent};
    use solvane_rules::inventory::{ItemOp, Loc};

    use solvane_rules::test_rules as rules;

    fn embassy_step(feet: [f32; 3]) -> Intent {
        Intent::Moved {
            feet,
            velocity: [0., 0., -3.],
            grounded: true,
            yaw_deg: 180.,
            swimming: false,
            under: false,
            climb: Default::default(),
        }
    }

    fn embassy_host() -> Host {
        let mut h = Host::new(rules(), OpenGround, "Gatehouse", vec![]);
        let near = crate::embassies::Station {
            city: "sylvaris",
            name: "Sylvaris",
            hub: true,
            feet: [0.; 3],
            yaw: 0.,
        };
        let far = crate::embassies::Station {
            feet: [500., 20., 0.],
            yaw: 90.,
            hub: false,
            ..near
        };
        let size = [2.5, 3.6];
        assert!(h.install_embassies(&[near], size).is_err());
        assert!(h.install_embassies(&[near, far, far], size).is_err());
        assert!(h.doorways().is_empty());
        h.install_embassies(&[far, near], size).unwrap();
        h
    }

    #[test]
    fn embassy_hint_is_only_for_a_walker_facing_the_front_of_the_arch() {
        let root = solvane_base::repo::game();
        let folk = crate::townsfolk::FolkSpec::load(&root).unwrap();
        let map = solvane_areas::world::WorldMap::load(&root.join("../data"), "veridia").unwrap();
        let mut h = embassy_host().with_world_map(std::sync::Arc::new(map));
        let me = h.join("Walker", [0., 0., 8.], 180.);
        // Sylvaris has no posted watch. Promise nothing about road safety.
        assert_eq!(
            h.embassy_hint(me, &folk).unwrap(),
            "Sylvaris · Same gate back · Bind unchanged"
        );
        for (feet, yaw) in [
            ([0., 0., 15.], 180.), // plaza
            ([0., 0., 2.], 0.),    // landing, facing away
            ([0., 0., -1.], 180.), // behind the doorway
            ([0., 4., 1.], 180.),  // roof
            ([4., 0., 2.], 180.),  // side gallery
        ] {
            h.put_player(me, feet, yaw);
            assert!(h.embassy_hint(me, &folk).is_none());
        }
    }

    #[test]
    fn embassy_hint_tracks_the_walkers_own_standing_without_blocking_the_gate() {
        use solvane_rules::society::Guards;
        let root = solvane_base::repo::game();
        let folk = crate::townsfolk::FolkSpec::load(&root).unwrap();
        let map = std::sync::Arc::new(
            solvane_areas::world::WorldMap::load(&root.join("../data"), "veridia").unwrap(),
        );
        let stations: Vec<_> = solvane_areas::embassies::markers(&map)
            .filter(|s| s.city == "valenport")
            .collect();
        let mut h = Host::new(rules(), OpenGround, "Gatehouse", vec![]).with_world_map(map.clone());
        h.install_embassies(&stations, [2.5, 3.6]).unwrap();
        let door = h.doorways()[0].clone();
        let yaw = door.near.yaw_deg + 180.;
        let [s, c] = flat::toward(door.near.yaw_deg);
        let [x, y, z] = door.near.at;
        let here = [x + s, y, z + c];
        let friend = h.join("Friend", here, yaw);
        let me = h.join("Walker", here, yaw);
        let faction = crate::embassies::watch_faction(rules(), &folk, "valenport").unwrap();
        assert_eq!(faction, "valenport_guard");
        let before = h.embassy_hint(friend, &folk).unwrap();
        assert_eq!(h.embassy_hint(me, &folk).unwrap(), before);
        for (guards, text) in [
            (Guards::Warn, "Guards warn, then attack"),
            (Guards::Attack, "Guards attack on sight"),
        ] {
            let tier = rules()
                .factions
                .tiers
                .iter()
                .find(|t| t.guards == guards)
                .unwrap();
            let delta = tier.min - h.standing_of(me, faction);
            h.change_standing(me, &[(faction.into(), delta)]);
            let hint = h.embassy_hint(me, &folk).unwrap();
            assert!(
                hint.starts_with("Valenport") && hint.contains(text),
                "{hint}"
            );
            assert_eq!(h.embassy_hint(friend, &folk).unwrap(), before);
        }
        let snap = crate::host::Publisher::new().snapshot(&h, 0.);
        let guest = Host::from_snapshot(rules(), OpenGround, "Gatehouse", vec![], None, &snap, me)
            .unwrap()
            .with_world_map(map);
        assert_eq!(guest.embassy_hint(me, &folk), h.embassy_hint(me, &folk));
        h.apply_intent(me, embassy_step([x - s, y, z - c]));
        assert!(flat::dist(h.player(me).unwrap().feet, door.far.at) < 3.);
        assert_eq!(h.player(me).unwrap().home, here);
    }

    #[test]
    fn every_embassy_is_free_permanent_and_walkable_both_ways() {
        let data = solvane_base::repo::data();
        let map = solvane_areas::world::WorldMap::load(&data, "veridia").unwrap();
        let stations: Vec<_> = solvane_areas::embassies::markers(&map).collect();
        let size = crate::portals::PortalLooks::load(&data.join("looks/portals.json"))
            .unwrap()
            .doorway;
        let folk = crate::townsfolk::FolkSpec::load(solvane_base::repo::game()).unwrap();
        let mut h = Host::new(rules(), OpenGround, "Gatehouse", vec![])
            .with_world_map(std::sync::Arc::new(map));
        h.install_embassies(&stations, [size.width_m, size.height_m])
            .unwrap();
        assert_eq!(h.doorways().len(), 9);
        let me = h.join("Walker", [0.; 3], 0.);
        let before = h.inventory(me).unwrap().coin();
        let offset = |end: DoorEnd, metres: f32| flat::ahead(end.at, end.yaw_deg, metres);
        for door in h.doorways().to_vec() {
            assert_eq!(door.look, DoorLook::Embassy);
            assert!(door.until.is_none() && door.by.is_none());
            let city = stations
                .iter()
                .find(|p| p.hub && p.feet == door.near.at)
                .unwrap()
                .city;
            assert_eq!(door.to.as_deref(), Some(city));
            assert!(stations
                .iter()
                .any(|p| !p.hub && p.feet == door.far.at && p.city == city));
            h.put_player(me, offset(door.near, 0.2), door.near.yaw_deg + 180.);
            h.move_order(me);
            for (a, b) in [(door.near, door.far), (door.far, door.near)] {
                let name = stations
                    .iter()
                    .find(|s| s.feet == a.at)
                    .unwrap()
                    .destination_name();
                let hint = h.embassy_hint(me, &folk).unwrap();
                assert!(
                    hint.starts_with(name) && hint.contains("Same gate back"),
                    "{hint}"
                );
                assert!(hint.ends_with("Bind unchanged") && hint.chars().count() <= 72);
                h.apply_intent(me, embassy_step(offset(a, -0.1)));
                let to = h.move_order(me).unwrap().teleport.unwrap();
                assert!(flat::dist(to, offset(b, 2.)) < 0.01);
                assert_eq!(h.embassy_facing(to), Some(b.yaw_deg));
                assert_eq!(h.player(me).unwrap().home, [0.; 3]);
                assert!(h.embassy_hint(me, &folk).is_none());
                let unit = h.player(me).unwrap().unit;
                assert!(h.fight.unnoticed(unit));
                assert!(h.fight.transit_blocks(unit, unit));
                h.apply_intent(me, Intent::PortalArrived);
                assert!(!h.fight.unnoticed(unit));
                assert!(!h.fight.transit_blocks(unit, unit));
                h.portal_tick(1000.);
                // Turn to read the return gate.
                h.put_player(me, to, b.yaw_deg + 180.);
                h.move_order(me);
            }
        }
        assert_eq!(h.doorways().len(), 9);
        assert!(h.player(me).unwrap().kit.attuned.is_empty());
        assert_eq!(h.inventory(me).unwrap().coin(), before);
    }

    #[test]
    fn embassy_crossing_needs_a_step_and_cannot_bounce_or_escape_combat() {
        let mut h = embassy_host();
        let me = h.join("Walker", [0., 0., 0.2], 180.);
        let cross = embassy_step([0., 0., -0.2]);
        h.apply_intent(me, embassy_step([502., 20., 0.]));
        assert_eq!(h.player(me).unwrap().feet, [0., 0., 0.2]);
        for (x, y) in [(0., 3.), (1.5, 0.)] {
            h.put_player(me, [x, y, 0.2], 180.);
            h.apply_intent(me, embassy_step([x, y, -0.2]));
            assert_eq!(h.player(me).unwrap().feet, [x, y, -0.2]);
        }
        h.put_player(me, [0., 0., 0.2], 180.);
        h.apply_intent(me, cross.clone());
        let landing = h.move_order(me).unwrap().teleport.unwrap();
        h.apply_intent(me, cross.clone()); // late departure report
        assert_eq!(h.player(me).unwrap().feet, landing);
        h.apply_intent(me, embassy_step([499.8, 20., 0.]));
        assert!(h.move_order(me).unwrap().teleport.is_none());
        h.portal_tick(1000.);
        let foe = h
            .spawn_mob("redjaw_scout", 10, [502., 20., 0.], 0., 0, 0)
            .unwrap();
        let unit = h.player(me).unwrap().unit;
        h.put_player(me, [0., 0., 0.2], 180.);
        h.apply_intent(me, cross.clone());
        assert!(h.take_events().iter().any(|e| matches!(
            e.event,
            Event::Refused {
                why: Refused::EmbassyUnsafe,
                ..
            }
        )));
        h.fight.aggro(foe, unit);
        h.put_player(me, [0., 0., 0.2], 180.);
        h.apply_intent(me, cross);
        assert!(h.take_events().iter().any(|e| matches!(
            e.event,
            Event::Refused {
                why: Refused::EmbassyBusy,
                ..
            }
        )));
        assert!(h.player(me).unwrap().feet[0] < 1.);
    }

    #[test]
    fn embassy_arrival_reaches_the_guest_companion_and_pet() {
        let mut h = embassy_host();
        let here = [0., 0., 0.2];
        let me = h
            .join_as("Ava", Kit::new("magician", "elf", 5), here, 180.)
            .unwrap();
        let owner = h.player(me).unwrap().unit;
        let pet = h.fight.restore_pet(owner, "earth_elemental").unwrap();
        let mate = h.join("Mate", here, 0.);
        h.mark_companion(mate);
        let other = h.join("Friend", here, 0.);
        let mut net = crate::host::Publisher::new();
        let snap = net.snapshot(&h, 0.);
        let mut guest =
            Host::from_snapshot(rules(), OpenGround, "Gatehouse", vec![], None, &snap, mate)
                .unwrap();
        assert_eq!(guest.doorways(), h.doorways());
        assert!(guest.install_embassies(&[], [2.5, 3.6]).is_err());
        guest.move_order(mate);
        h.take_events();
        h.apply_intent(me, embassy_step([0., 0., -0.2]));
        let to = h.player(me).unwrap().feet;
        assert!(to[0] >= 501.);
        assert!(flat::dist(h.fight.unit(pet).pos(), to) < 2.);
        assert_eq!(h.player(mate).unwrap().feet, to);
        assert_eq!(h.player(other).unwrap().feet, here);
        let events = h.take_events();
        guest.apply_tick(&net.tick(&h, &events, 0.), mate).unwrap();
        assert_eq!(guest.move_order(mate).unwrap().teleport, Some(to));
    }

    #[test]
    fn a_second_snapshot_tells_only_of_doors_that_changed_and_keeps_a_diver_under() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h.join("Ava", [0., 0., 0.], 0.);
        let end = |x: f32| DoorEnd {
            at: [x, 0., 0.],
            yaw_deg: 0.,
        };
        let stays = h.add_gate(end(5.), end(50.), [2., 3.]);
        let closes = h.add_gate(end(9.), end(90.), [2., 3.]);
        let copy = |h: &Host| {
            let snap = crate::host::Publisher::new().snapshot(h, 0.);
            Host::from_snapshot(rules(), OpenGround, "Downs", vec![], None, &snap, me).unwrap()
        };
        let mut old = copy(&h);
        assert_eq!(old.take_events().len(), 2, "a newcomer hears of both");
        old.player_mut_for_test(me).swim.under = true;
        h.portals.live.retain(|d| d.id != closes);
        let opens = h.add_gate(end(20.), end(200.), [2., 3.]);
        let mut new = copy(&h);
        new.keep_local(&old, me);
        assert!(new.player(me).unwrap().swim.under);
        let told: Vec<_> = new
            .take_events()
            .into_iter()
            .map(|e| match e.event {
                Event::DoorOpened(d) => (d.id, true),
                Event::DoorClosed { id } => (id, false),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(told, [(closes, false), (opens, true)]);
        assert!(new.doorways().iter().any(|d| d.id == stays));
    }

    fn stone(h: &mut Host, who: PlayerId) -> Result<Doorway, String> {
        h.take_events();
        h.apply_intent(who, Intent::HomeStone);
        let mut opened = None;
        for e in h.take_events() {
            match e.event {
                Event::DoorOpened(d) => opened = Some(d),
                Event::HomeStoneRefused { who: w, why } if w == who => return Err(why),
                _ => {}
            }
        }
        opened.ok_or_else(|| "nothing happened".into())
    }

    #[test]
    fn the_home_stone_opens_a_doorway_home_then_rests() {
        let stone_rules = &rules().world.bind.home_stone;
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h
            .join_as("Ava", Kit::new("warrior", "human", 5), [500., 0., 0.], 90.)
            .unwrap();
        h.set_home(me, [0., 0., 0.]);
        assert!(
            h.inventory(me).unwrap().has_home_stone(),
            "every character carries one"
        );
        let door = stone(&mut h, me).unwrap();
        // In front of the player (facing +X), facing them; the far end on the bind point.
        assert!(
            (door.near.at[0] - (500. + DOOR_AHEAD_M)).abs() < 0.01,
            "{door:?}"
        );
        assert!((door.near.yaw_deg - 270.).abs() < 0.01, "{door:?}");
        assert_eq!(door.far.at, [0., 0., 0.]);
        assert_eq!((door.by, door.to.as_deref()), (Some(me), None));
        assert_eq!(door.until, Some(h.time_s() + stone_rules.open_s));
        assert_eq!(h.doorways().len(), 1);
        // Then it rests: a second use says how long.
        assert_eq!(h.home_stone_rest(me), stone_rules.rest_s);
        let why = stone(&mut h, me).unwrap_err();
        assert!(why.contains("resting (30:00)"), "{why}");
        assert_eq!(h.doorways().len(), 1);
        // Rested: it opens again.
        h.player_mut_for_test(me).kit.home_stone_ready_s = h.time_s();
        assert!(stone(&mut h, me).is_ok());
    }

    #[test]
    fn the_home_stone_stays_put_and_refuses_at_home_and_when_dead() {
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        let me = h
            .join_as("Ava", Kit::new("warrior", "human", 5), [10., 0., 0.], 0.)
            .unwrap();
        h.set_home(me, [0., 0., 0.]);
        assert!(stone(&mut h, me)
            .unwrap_err()
            .contains("already at your bind point"));
        // No item op reaches it: it has no place in the bags.
        let inv = h.inventory(me).unwrap();
        assert!(inv
            .cells()
            .iter()
            .all(|(l, _)| matches!(l, Loc::Pack(_) | Loc::Bag { .. })));
        h.apply_intent(me, Intent::Item(ItemOp::Destroy { from: Loc::Pack(0) }));
        assert!(h.inventory(me).unwrap().has_home_stone());
        h.set_home(me, [400., 0., 0.]);
        h.apply_intent(me, Intent::Cheat(Cheat::Die));
        assert_eq!(stone(&mut h, me).unwrap_err(), Refused::Dead.message());
        assert_eq!(h.home_stone_rest(me), 0.0, "a refused use costs no rest");
    }

    #[test]
    fn rest_reads_as_minutes_and_seconds() {
        assert_eq!(rest_text(1800.0), "30:00");
        assert_eq!(rest_text(61.2), "1:02");
        assert_eq!(rest_text(0.0), "0:00");
    }
}
