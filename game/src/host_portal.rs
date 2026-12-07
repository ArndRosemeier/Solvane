//! Portals on the host: travel nodes (Way-Spires, Star-Circles), attuning
//! them by touch, and the doorways the portal spells open.
//!
//! The fight only casts a portal ability (its `portal` effect does nothing
//! there). The host remembers where the caster asked to go, says so when the
//! cast starts (so Engine loads the far side during the cast), opens a
//! doorway in front of the caster when the cast lands and closes it after
//! `open_s`. Walking through is Engine's (`World::travel`): the player's new
//! feet come back in the next motion report like any other move.
//!
//! The doorway itself is a [`Doorway`]: the same piece can stand in the
//! world for good (a dungeon entrance), with no spell behind it.

use super::{flat, Event, Host, Refused};
use crate::intent::PlayerId;
use serde::{Deserialize, Serialize};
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
        }
    }
}

/// A see-through doorway between two places: a spell's, while it is open,
/// or one that stands in the world for good (a dungeon entrance).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Doorway {
    pub id: u32,
    pub look: DoorLook,
    /// The near end (in front of the caster) and the far end.
    pub near: DoorEnd,
    pub far: DoorEnd,
    /// Who opened it, if a spell did.
    pub by: Option<PlayerId>,
    /// The node it leads to, if any.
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

impl Host {
    /// The map's travel nodes (the game reads them from `map.json`).
    pub fn set_travel_nodes(&mut self, nodes: Vec<TravelNode>) {
        self.nodes = nodes;
    }

    pub fn travel_nodes(&self) -> &[TravelNode] {
        &self.nodes
    }

    /// Adds a travel node, in place of one of the same id (the GM gate's
    /// destinations arrive one by one as the game works out where they are).
    pub fn add_travel_node(&mut self, node: TravelNode) {
        match self.nodes.iter_mut().find(|n| n.id == node.id) {
            Some(n) => *n = node,
            None => self.nodes.push(node),
        }
    }

    /// True when `who` may open a portal to `n`: attuned by touch, or a GM
    /// gate destination (whoever has the Gate needs no attuning).
    fn reaches(&self, who: PlayerId, n: &TravelNode) -> bool {
        n.network == TravelNetwork::Destinations
            || self
                .players
                .get(&who)
                .is_some_and(|p| p.kit.attuned.contains(&n.id))
    }

    /// The doorways open now.
    pub fn doorways(&self) -> &[Doorway] {
        &self.doorways
    }

    /// A doorway that stands for good (a dungeon's mouth): `near` is the
    /// end in the world, `far` the one inside. Returns its id.
    pub fn add_gate(&mut self, near: DoorEnd, far: DoorEnd, size: [f32; 2]) -> u32 {
        let id = self.next_doorway;
        self.next_doorway += 1;
        let door = Doorway {
            id,
            look: DoorLook::Cave,
            near,
            far,
            by: None,
            to: None,
            until: None,
            size: Some(size),
        };
        self.doorways.push(door.clone());
        self.emit(Event::DoorOpened(door));
        id
    }

    /// The nodes `who` could open a portal to with `ability` now (attuned,
    /// of the ability's network, not broken, not the one they stand at).
    pub fn portal_choices(&self, who: PlayerId, ability: &str) -> Vec<&TravelNode> {
        let Some(p) = self.players.get(&who) else {
            return vec![];
        };
        let Some(fx) = self
            .fight
            .unit(p.unit)
            .sheet()
            .abilities
            .iter()
            .find(|a| a.id == ability)
            .and_then(|a| a.effects.portal.clone())
        else {
            return vec![];
        };
        self.nodes
            .iter()
            .filter(|n| n.network == fx.network && !n.broken && self.reaches(who, n))
            .filter(|n| flat(p.feet, [n.at[0], 0.0, n.at[1]]) > here_m(n.network))
            .collect()
    }

    /// `who` casts `ability` (a portal spell) to the node `to`.
    pub(super) fn aim_portal(&mut self, who: PlayerId, ability: String, to: String) {
        let Some(p) = self.players.get(&who) else {
            return;
        };
        let unit = p.unit;
        let Some(fx) = self
            .fight
            .unit(unit)
            .sheet()
            .abilities
            .iter()
            .find(|a| a.id == ability)
            .and_then(|a| a.effects.portal.clone())
        else {
            self.emit(Event::Refused {
                who,
                why: Refused::UnknownAbility,
            });
            return;
        };
        let why = match self.nodes.iter().find(|n| n.id == to) {
            None => Some(Refused::UnknownPlace),
            Some(n) if n.network != fx.network => Some(Refused::UnknownPlace),
            Some(n) if !self.reaches(who, n) => Some(Refused::NotAttuned),
            Some(n) if n.broken => Some(Refused::NodeBroken),
            Some(n) if flat(p.feet, [n.at[0], 0.0, n.at[1]]) <= here_m(n.network) => {
                Some(Refused::AlreadyThere)
            }
            Some(_) => None,
        };
        if let Some(why) = why {
            self.emit(Event::Refused { who, why });
            return;
        }
        let me = self.fight.unit(unit).target();
        match self.fight.use_ability(unit, &ability, me) {
            Ok(_) => {
                if let Some(p) = self.players.get_mut(&who) {
                    p.portal = Some(PortalAim { ability, node: to });
                }
            }
            Err(r) => {
                let why = Refused::from_fight(&r);
                self.emit(Event::Refused { who, why });
            }
        }
        self.drain_fight();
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
        let Some(node) = self.nodes.iter().find(|n| n.id == aim.node).cloned() else {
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
                    .sheet()
                    .abilities
                    .iter()
                    .find(|a| a.id == aim.ability)
                    .and_then(|a| a.effects.portal.clone())
                    .expect("aimed at a portal ability");
                let yaw = p.yaw_deg.to_radians();
                let ahead = [yaw.sin(), 0.0, yaw.cos()];
                let near = DoorEnd {
                    at: [
                        p.feet[0] + ahead[0] * DOOR_AHEAD_M,
                        p.feet[1],
                        p.feet[2] + ahead[2] * DOOR_AHEAD_M,
                    ],
                    // The opening faces the caster.
                    yaw_deg: (p.yaw_deg + 180.0).rem_euclid(360.0),
                };
                let id = self.next_doorway;
                self.next_doorway += 1;
                let door = Doorway {
                    id,
                    look: DoorLook::of(node.network),
                    near,
                    far: node_end(&node),
                    by: Some(who),
                    to: Some(node.id.clone()),
                    until: Some(self.time_s() + fx.open_s),
                    size: None,
                };
                self.players.get_mut(&who).expect("found above").portal = None;
                self.doorways.push(door.clone());
                self.emit(Event::DoorOpened(door));
            }
            _ => {
                self.players.get_mut(&who).expect("found above").portal = None;
                self.emit(Event::PortalFizzled { who });
            }
        }
    }

    /// Doorways whose time is up close; players touching a node attune it.
    pub(super) fn portal_tick(&mut self, now: f32) {
        let shut: Vec<u32> = self
            .doorways
            .iter()
            .filter(|d| d.until.is_some_and(|t| now >= t))
            .map(|d| d.id)
            .collect();
        for id in shut {
            self.doorways.retain(|d| d.id != id);
            self.emit(Event::DoorClosed { id });
        }
        let mut touched = vec![];
        for (who, p) in &self.players {
            // (A GM gate destination is a spot, not a monument to touch.)
            for n in (self.nodes.iter()).filter(|n| n.network != TravelNetwork::Destinations) {
                if !p.kit.attuned.contains(&n.id)
                    && flat(p.feet, [n.at[0], 0.0, n.at[1]]) <= ATTUNE_M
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

fn node_end(n: &TravelNode) -> DoorEnd {
    DoorEnd {
        at: n.door,
        yaw_deg: n.door_yaw,
    }
}
