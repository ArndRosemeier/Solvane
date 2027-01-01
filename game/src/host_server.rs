//! The host as the world of the game server (`solvane_server`): what the
//! server ticks and sends from. The game keeps its `Host`, and lends it to
//! the server once a rules tick through a [`HostWorld`], so the world the
//! screen draws and the world players are sent are one and the same.
//!
//! What goes where (see `server/SOLVANE_CHANGES.md`):
//! - a unit's [`Born`] recipe when it comes into a player's circle, its
//!   [`UnitNet`] (fight state without the position, camp life, gear, corpse)
//!   when that changes, and its motion as positions;
//! - the host's events, each to whom it concerns ([`reach`]);
//! - [`WorldNet`], what every player shares (clock, doors, fixtures);
//! - each player's seat, privately.

use super::mechanisms::DoorSignal;
use super::net::{avatar_net, mob_net, AvatarNet, Born, MobNet};
use super::portal::Doorway;
use super::{Corpse, Event, Host, Stamped};
use crate::intent::{Intent, PlayerId};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use solvane_rules::fight::mirror::UnitMirror;
use solvane_rules::fight::FightEvent;
use solvane_rules::save::CharacterSave;
use solvane_rules::happenings::EventsState;
use solvane_rules::sluice::Cycle;
use solvane_rules::UnitId;
use solvane_server::{
    ClientId, Game, Live, Motion, Reach, Reader, Simulation, Wire, WireError, Writer,
};

/// The server's name for a unit: the same number as the fight's.
use solvane_server::UnitId as Wired;

pub(crate) fn wired(u: UnitId) -> Wired {
    Wired(u32::try_from(u).expect("fewer than 4 billion units"))
}

pub(crate) fn unwired(u: Wired) -> UnitId {
    u.0 as UnitId
}
use std::collections::BTreeMap;

/// The longest message one value may take on the wire (a full character).
const MAX_JSON: usize = 4 << 20;

fn put_json<T: Serialize>(w: &mut Writer, v: &T) {
    let bytes = serde_json::to_vec(v).expect("the game's own data serialises");
    w.bytes(&bytes);
}

fn take_json<T: DeserializeOwned>(r: &mut Reader) -> Result<T, WireError> {
    let bytes = r.bytes(MAX_JSON)?;
    serde_json::from_slice(bytes).map_err(|_| WireError("bad game data"))
}

/// Wire impls through serde for now: positions, the bulk of the traffic, are
/// packed by the server itself; these go only on change. Binary later.
macro_rules! json_wire {
    ($($t:ty),*) => {$(
        impl Wire for $t {
            fn put(&self, w: &mut Writer) {
                put_json(w, self);
            }
            fn take(r: &mut Reader) -> Result<Self, WireError> {
                take_json(r)
            }
        }
    )*};
}

/// The character a player brings.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Brought(pub CharacterSave);

/// What changes now and then on a unit and those who see it need.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UnitNet {
    /// Fight state, with the position left at zero: positions travel apart.
    pub fight: UnitMirror,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mob: Option<MobNet>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar: Option<Box<AvatarNet>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corpses: Option<Vec<Corpse>>,
}

/// What every player shares about the world beyond its units.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorldNet {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) lane: Option<super::apprentice::Lane>,
    pub difficulty: solvane_rules::data::Challenge,
    /// The host's XP multiplier (`Host::xp_rate`), for what a guest is shown.
    pub xp_rate: f32,
    /// The world clock in whole seconds (the sky needs no more).
    pub clock_s: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forced_weather: Option<crate::weather::WeatherOverride>,
    pub doorways: Vec<Doorway>,
    pub opened_fixtures: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub door_stands: BTreeMap<String, solvane_rules::save::DoorStand>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) fronts: Vec<super::front::FrontNet>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) sides: Vec<[bool; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) holders: Vec<super::holders::Home>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) carrion: Vec<super::birds::Carrion>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hoist_runs: Vec<crate::dungeon::hoist::clock::Run>,
    pub sluice: Cycle,
    pub pyre_deadlines: BTreeMap<String, u64>,
    pub(super) door_signals: Vec<DoorSignal>,
    /// The host's tick less the server's: both go up by one each tick, so a
    /// player finds the host's tick from the server's without it being sent.
    pub tick_offset: i64,
    /// The fight's clock at server tick 0, and its step (the fight's clock
    /// is `fight_at_zero_s + server tick * fight_dt`).
    pub fight_at_zero_s: f32,
    pub fight_dt: f32,
    /// What players bought off the vendors' tables today.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sold_off: Vec<solvane_rules::trade::SoldOff>,
    #[serde(default, skip_serializing_if = "EventsState::is_empty")]
    pub events: EventsState,
}

/// A player's own seat: which `PlayerId` they are in the host's world.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeatNet(pub PlayerId);

json_wire!(Brought, Intent, Born, UnitNet, Stamped, WorldNet, SeatNet);

/// The messages Solvane's server speaks.
pub struct Solvane;

impl Game for Solvane {
    type Character = Brought;
    type Intent = Intent;
    type Info = Born;
    type State = UnitNet;
    type Event = Stamped;
    type Private = SeatNet;
    type Shared = WorldNet;
}

/// Which seat each connected player has. The player at the screen of a
/// hosting game is `PlayerId(0)` and no client; clients get 1, 2, ...
#[derive(Debug, Default)]
pub struct Seats {
    by_client: BTreeMap<ClientId, PlayerId>,
}

impl Seats {
    pub fn of(&self, client: ClientId) -> Option<PlayerId> {
        self.by_client.get(&client).copied()
    }

    pub fn client_of(&self, who: PlayerId) -> Option<ClientId> {
        self.by_client
            .iter()
            .find(|(_, w)| **w == who)
            .map(|(c, _)| *c)
    }

    /// The lowest seat no one holds, from 1 (0 is the host's own player).
    fn free(&self, host: &Host) -> PlayerId {
        (1..)
            .map(PlayerId)
            .find(|w| host.player(*w).is_none() && !self.by_client.values().any(|v| v == w))
            .expect("seats are many")
    }

    /// The seats held now.
    pub fn seated(&self) -> impl Iterator<Item = PlayerId> + '_ {
        self.by_client.values().copied()
    }

    pub fn len(&self) -> usize {
        self.by_client.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_client.is_empty()
    }
}

/// Where a joining player stands, given the world as it is and the
/// character they bring (its saved place, if any).
pub type Arrive<'a> = &'a dyn Fn(&Host, PlayerId, &CharacterSave) -> ([f32; 3], f32);
/// Moves mobs on the land for `dt` seconds after a rules tick (the standalone
/// server; inside the game the play loop moves them on Engine's land).
pub type Mover<'a> = &'a mut dyn FnMut(&mut Host, f32);

/// The host lent to the server for one tick.
pub struct HostWorld<'a> {
    pub host: &'a mut Host,
    pub seats: &'a mut Seats,
    /// The world clock (seconds of world time), for the shared state.
    pub clock_s: f64,
    pub arrive: Arrive<'a>,
    pub mover: Option<Mover<'a>>,
    /// The server tick this lending is for (the server's count once it ticked).
    pub server_tick: u64,
}

impl HostWorld<'_> {
    fn unit_net(&self, u: UnitId) -> UnitNet {
        let host = &*self.host;
        let mut fight = host.fight.mirror(u);
        fight.pos = Default::default();
        UnitNet {
            fight,
            mob: host.mobs.get(&u).map(|m| mob_net(host, m)),
            avatar: host
                .players
                .values()
                .find(|p| p.unit == u)
                .map(|p| Box::new(avatar_net(p))),
            corpses: host.corpses.get(&u).cloned(),
        }
    }

    /// The unit of `who`, if they play.
    fn unit_of(&self, who: PlayerId) -> Option<UnitId> {
        self.host.player(who).map(|p| p.unit)
    }

    /// Who an event concerns. A fight event goes to those who see the unit it
    /// happened to; a player's own business (bags, refusals, quests) to that
    /// player; what everyone hears to everyone. A new event must be placed
    /// here (no `_` arm on purpose).
    fn reach(&self, e: &Event) -> Reach {
        let client = |who: PlayerId| match self.seats.client_of(who) {
            Some(c) => Reach::Client(c),
            // The host's own player is no client: nobody else needs it.
            None => Reach::Nobody,
        };
        let seen = |who: PlayerId| match self.unit_of(who) {
            Some(u) => Reach::Unit(wired(u)),
            None => client(who),
        };
        match e {
            Event::Fight(f) => match fight_unit(f) {
                Some(u) => Reach::Unit(wired(u)),
                None => Reach::Everyone,
            },
            // What the party hears of, and what is about the world itself.
            Event::PartyChat { .. }
            | Event::Joined { .. }
            | Event::PlayerLeft { .. }
            | Event::ProgressKeyFound { .. }
            | Event::GroundKnocks { .. }
            | Event::DoorStruck { .. }
            | Event::Tried { .. }
            | Event::DoorGave { .. }
            | Event::DoorSwung { .. }
            | Event::MobSpawned { .. }
            | Event::BirdsRise { .. }
            | Event::MobGone { .. }
            | Event::LootEmpty { .. }
            | Event::DoorOpened(_)
            | Event::DoorClosed { .. } => Reach::Everyone,
            // Two players' business: each screen reads its own side of it.
            Event::ExchangeAsked { .. }
            | Event::ExchangeOpened { .. }
            | Event::Exchanged { .. }
            | Event::ExchangeEnded { .. }
            | Event::Raised { .. }
            | Event::Called { .. }
            | Event::RemainsSummoned { .. }
            | Event::Conjured { .. }
            | Event::SentHome { .. } => Reach::Everyone,
            Event::MobLeashed { unit } | Event::TrapSprung { unit, .. } | Event::AlarmRaised { by: unit, .. } | Event::CrewSays { by: unit, .. } => Reach::Unit(wired(*unit)),
            // Seen and heard by those who see the player.
            Event::Jumped { who }
            | Event::Landed { who, .. }
            | Event::Slipped { who }
            | Event::Water { who, .. }
            | Event::PortalChannel { who, .. }
            | Event::PortalFizzled { who } => seen(*who),
            // A player's own business.
            Event::EnteredRegion { who, .. }
            | Event::Front { who, .. }
            | Event::Sides { who, .. }
            | Event::Arrived { who, .. }
            | Event::Left { who, .. }
            | Event::Refused { who, .. }
            | Event::DoorShut { who, .. }
            | Event::Targeted { who, .. }
            | Event::LootReady { who, .. }
            | Event::Looted { who, .. }
            | Event::SealEarned { who, .. }
            | Event::CacheLooted { who, .. }
            | Event::HazardWarning { who, .. }
            | Event::LightTurns { who, .. }
            | Event::WaterTurns { who, .. }
            | Event::ItemHandled { who, .. }
            | Event::Equipped { who }
            | Event::MasteryChosen { who, .. }
            | Event::MasteryRefused { who, .. }
            | Event::AugmentStarted { who, .. }
            | Event::AugmentsSet { who, .. }
            | Event::RunesMoved { who, .. }
            | Event::BarsSet { who, .. }
            | Event::BarsRefused { who, .. }
            | Event::AugmentRefused { who, .. }
            | Event::Traded { who, .. }
            | Event::Served { who, .. }
            | Event::WarmBun { who }
            | Event::ServiceRefused { who, .. }
            | Event::TradeRefused { who, .. }
            | Event::ItemRefused { who, .. }
            | Event::Xp { who, .. }
            | Event::LevelUp { who, .. }
            | Event::Trained { who, .. }
            | Event::ScrollBought { who, .. }
            | Event::Scribed { who, .. }
            | Event::Said { who, .. }
            | Event::Quest { who, .. }
            | Event::QuestRefused { who, .. }
            | Event::Debt { who, .. }
            | Event::Warned { who, .. }
            | Event::Standing { who, .. }
            | Event::Attuned { who, .. }
            | Event::Cheated { who, .. }
            | Event::Fell { who, .. }
            | Event::Released { who }
            | Event::Unstuck { who }
            | Event::Recovered { who, .. }
            | Event::PutAt { who, .. }
            | Event::LockPicked { who }
            | Event::Illusion { who, .. }
            | Event::HomeStoneGiven { who }
            | Event::HomeStoneRefused { who, .. }
            | Event::KeepsakeGiven { who, .. }
            | Event::PictureRefused { who, .. } => client(*who),
        }
    }
}

/// The unit a fight event happened to: those who see it get the event. A
/// new kind of event must name its unit here (no `_` arm on purpose).
fn fight_unit(e: &FightEvent) -> Option<UnitId> {
    use FightEvent as F;
    Some(match e {
        F::Engaged { unit, .. }
        | F::Disengaged { unit, .. }
        | F::CastStarted { unit, .. }
        | F::CastStopped { unit, .. }
        | F::Used { unit, .. }
        | F::Swing { unit, .. }
        | F::StatusOn { unit, .. }
        | F::StatusOff { unit, .. }
        | F::Interrupted { unit, .. }
        | F::Moved { unit, .. }
        | F::Died { unit, .. }
        | F::Raised { unit, .. }
        | F::Revived { unit, .. } => *unit,
        F::GroundLaid { by, .. } => *by,
        // Everybody may drop a patch they never saw.
        F::GroundGone { .. } => return None,
        F::Hit { target, .. } | F::Missed { target, .. } | F::Healed { target, .. } => *target,
    })
}

impl Simulation for HostWorld<'_> {
    type G = Solvane;

    fn join(&mut self, client: ClientId, name: &str, character: Brought) -> Result<(), String> {
        let who = self.seats.free(self.host);
        let mut save = character.0;
        let (feet, yaw) = (self.arrive)(self.host, who, &save);
        if !name.trim().is_empty() && save.name.trim().is_empty() {
            save.name = name.to_string();
        }
        self.host.join_saved_as(who, &save, feet, yaw)?;
        self.seats.by_client.insert(client, who);
        Ok(())
    }

    fn leave(&mut self, client: ClientId) {
        if let Some(who) = self.seats.by_client.remove(&client) {
            self.host.leave(who);
        }
    }

    fn intent(&mut self, client: ClientId, intent: Intent) {
        if let Some(who) = self.seats.of(client) {
            self.host.apply_intent(who, intent);
        }
    }

    fn step(&mut self, dt: f32) {
        self.host.tick();
        if let Some(mover) = self.mover.as_mut() {
            mover(self.host, dt);
        }
    }

    fn units(&self, out: &mut Vec<Live>) {
        let host = &*self.host;
        let life = |u| host.fight.life(u);
        for m in host.mobs.values().filter(|m| !m.gone()) {
            let speed = if m.dead_since.is_some() {
                0.0
            } else {
                m.speed_mps
            };
            out.push(Live {
                unit: wired(m.unit),
                life: life(m.unit),
                motion: Motion {
                    pos: m.feet,
                    yaw_deg: m.yaw_deg,
                    heading_deg: m.yaw_deg,
                    speed,
                },
                // A charmed mob still walks with its own body, but is a party
                // member even on a guest at the other end of the map.
                wide: host.fight.unit(m.unit).owner().and_then(|u| host.player_of(u)).is_some(),
            });
        }
        // Players and their pets: every player sees their party wherever it is.
        for p in host.players.values() {
            out.push(Live {
                unit: wired(p.unit),
                life: life(p.unit),
                motion: Motion {
                    pos: p.feet,
                    yaw_deg: p.yaw_deg,
                    heading_deg: p.yaw_deg,
                    speed: p.speed_mps,
                },
                wide: true,
            });
        }
        // Keep a fallen summon in sight through delivery of its Died event.
        // The server drops events for units that leave on the same tick.
        let fallen: std::collections::BTreeSet<_> = host.recent_deaths()
            .take_while(|(tick, _)| host.tick.saturating_sub(*tick) <= 1)
            .map(|(_, u)| u).collect();
        // Every living pet (a mob's too: it has no body of its own to walk).
        for (u, unit) in host.fight.units().iter().enumerate() {
            let Some(owner) = unit
                .owner()
                .filter(|_| unit.pet_kind().is_some() && (unit.alive() || fallen.contains(&u)))
            else {
                continue;
            };
            out.push(Live {
                unit: wired(u),
                life: life(u),
                motion: Motion::standing(unit.pos(), 0.0),
                wide: host.player_of(owner).is_some(),
            });
        }
    }

    fn info(&self, unit: Wired) -> Born {
        self.host.born_of(unwired(unit))
    }

    fn state(&self, unit: Wired) -> UnitNet {
        self.unit_net(unwired(unit))
    }

    fn viewer(&self, client: ClientId) -> Option<(Wired, [f32; 3])> {
        let p = self.host.player(self.seats.of(client)?)?;
        Some((wired(p.unit), p.feet))
    }

    fn take_events(&mut self, out: &mut Vec<(Reach, Stamped)>) {
        for e in self.host.take_net_events() {
            out.push((self.reach(&e.event), e));
        }
    }

    fn private(&self, client: ClientId) -> Option<SeatNet> {
        self.seats.of(client).map(SeatNet)
    }

    fn shared(&self) -> WorldNet {
        let host = &*self.host;
        WorldNet {
            lane: host.hunt.lane,
            difficulty: host.fight.difficulty(),
            xp_rate: host.xp_rate,
            clock_s: self.clock_s.floor() as i64,
            forced_weather: host.forced_weather(),
            doorways: host.doorways().to_vec(),
            opened_fixtures: host.opened_fixtures().to_vec(),
            door_stands: host.door_stands().clone(),
            fronts: host.fronts_net(),
            sides: host.sides_net(),
            holders: host.holders_net(),
            carrion: host.carrion().to_vec(),
            hoist_runs: host.hoist_runs.clone(),
            sluice: host.sluice(),
            pyre_deadlines: host.pyre_deadlines().clone(),
            door_signals: host.door_signals().to_vec(),
            tick_offset: host.tick as i64 - self.server_tick as i64,
            // Rounded: the fight adds its step up in f32, so the exact
            // difference wanders, and a changed value is sent to everyone.
            fight_at_zero_s: ((host.fight.time() - self.server_tick as f32 * host.fight.dt())
                * 20.0)
                .round()
                / 20.0,
            fight_dt: host.fight.dt(),
            sold_off: host.sold_off(),
            events: host.events().clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Kit, OpenGround};
    use super::*;
    
    

    use solvane_rules::test_rules as rules;

    #[test]
    fn friends_hear_of_what_a_player_does_for_and_beside_them() {
        let mut host = Host::new(rules(), OpenGround, "Downs", vec![]);
        let mut seats = Seats::default();
        let mut who = vec![];
        for (n, name) in ["Ava", "Bo"].into_iter().enumerate() {
            let w = host
                .join_as(name, Kit::new("cleric", "human", 10), [n as f32, 0., 0.], 0.)
                .unwrap();
            seats.by_client.insert(ClientId(n as u32), w);
            who.push(w);
        }
        let arrive = |_: &Host, _: PlayerId, _: &CharacterSave| ([0.; 3], 0.);
        let world = HostWorld {
            host: &mut host,
            seats: &mut seats,
            clock_s: 0.,
            arrive: &arrive,
            mover: None,
            server_tick: 1,
        };
        let (me, friend) = (who[0], who[1]);
        let mine = Reach::Unit(wired(world.unit_of(me).unwrap()));
        // The one who raised, called or sent another reads a line of their own.
        for e in [
            Event::Raised { who: me, by: friend },
            Event::Called { who: me, by: friend },
            Event::SentHome { who: me, by: friend },
        ] {
            assert_eq!(world.reach(&e), Reach::Everyone, "{e:?}");
        }
        // A shared key is news for the whole party.
        let key = Event::ProgressKeyFound {
            who: me,
            finder: "Ava".into(),
            fixture_id: "gate".into(),
            key_name: "Brass Key".into(),
            pulled: false,
        };
        assert_eq!(world.reach(&key), Reach::Everyone);
        // A splash, and a portal's far end, are for those who see the player.
        let splash = Event::Water {
            who: me,
            change: crate::host::WaterChange::Entered,
        };
        assert_eq!(world.reach(&splash), mine);
        assert_eq!(world.reach(&Event::PortalFizzled { who: me }), mine);
        // Bags and purses stay a player's own.
        assert_eq!(world.reach(&Event::Equipped { who: me }), Reach::Client(ClientId(0)));
    }
}
