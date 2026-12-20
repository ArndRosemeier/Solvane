//! What the server knows of the game: the types it carries and the world it
//! ticks. The server itself knows nothing of fights, mobs or loot; the game
//! fills these in (see SOLVANE_CHANGES.md for how Solvane's `Host` will).

use crate::motion::Motion;
use crate::wire::{Reader, Wire, WireError, Writer};

/// A connected player, numbered by the transport.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClientId(pub u32);

/// A body in the world: a player, a mob, a pet, an animal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitId(pub u32);

impl Wire for ClientId {
    fn put(&self, w: &mut Writer) {
        w.varint(u64::from(self.0));
    }
    fn take(r: &mut Reader) -> Result<Self, WireError> {
        Ok(ClientId(r.take()?))
    }
}

impl Wire for UnitId {
    fn put(&self, w: &mut Writer) {
        w.varint(u64::from(self.0));
    }
    fn take(r: &mut Reader) -> Result<Self, WireError> {
        Ok(UnitId(r.take()?))
    }
}

/// The game's types, shared by the server and its clients.
pub trait Game {
    /// What a player brings when joining (their saved character).
    type Character: Wire;
    /// What a player wants (use an ability, pick up loot, move).
    type Intent: Wire;
    /// What a unit is, sent once when it comes into view: kind, look, level, name.
    type Info: Wire + Clone;
    /// What changes now and then on a unit: health, target, cast, statuses.
    /// Sent to those who see it whenever it differs from what they have.
    type State: Wire + Clone + PartialEq;
    /// Something that happened (a hit, a death, a door opening), sent once.
    type Event: Wire + Clone;
    /// What only its own player sees: bags, coin, quests, the character to save.
    /// Sent whenever it differs from what that player has.
    type Private: Wire + Clone + PartialEq;
    /// What every player shares about the world beyond its units: the clock,
    /// the difficulty, which doors and gates stand open. Sent to each player
    /// whenever it differs from what they have.
    type Shared: Wire + Clone + PartialEq;
}

/// Who an event is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reach {
    /// Every player (the time of day, a world message).
    Everyone,
    /// One player only.
    Client(ClientId),
    /// Those who see this unit (most fight events: name the unit it happened to).
    Unit(UnitId),
    /// Those within sight of this place (a door, a sound).
    Place([f32; 3]),
    /// No player: something only the world's own screen needs (a hosting
    /// player's own business, who is no client).
    Nobody,
}

/// One unit in the world this tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Live {
    pub unit: UnitId,
    /// Which life of this id: a world that reuses ids (a camp put back to
    /// sleep gives its slots to the next camp to wake) counts up here, and
    /// players who see the id then lose the old body and get the new one.
    pub life: u32,
    pub motion: Motion,
    /// Seen by every player wherever it is (the players themselves and
    /// their pets: a party sees its own members across the map). Everything
    /// else is seen only within a player's circle.
    pub wide: bool,
}

/// The world the server ticks: Solvane's host, without anything that draws.
/// The server does not own it: the game keeps its world and lends it to each
/// [`crate::Server::tick`], so the same `Host` the screen draws is the one the
/// server sends from.
pub trait Simulation {
    /// The messages this world speaks.
    type G: Game;
    /// A player arrives with `character`; their unit appears in the world.
    /// An error refuses them, with words they are shown.
    fn join(
        &mut self,
        client: ClientId,
        name: &str,
        character: <Self::G as Game>::Character,
    ) -> Result<(), String>;
    /// A player has gone (left, dropped or refused later).
    fn leave(&mut self, client: ClientId);
    /// A player's intent, applied as the host's own are today.
    fn intent(&mut self, client: ClientId, intent: <Self::G as Game>::Intent);
    /// One tick of `dt` seconds.
    fn step(&mut self, dt: f32);
    /// Every unit now, its life and its motion (the order does not matter).
    /// A unit that is not in the world (a camp asleep, a slot parked) is
    /// left out.
    fn units(&self, out: &mut Vec<Live>);
    fn info(&self, unit: UnitId) -> <Self::G as Game>::Info;
    fn state(&self, unit: UnitId) -> <Self::G as Game>::State;
    /// The player's own unit and where it stands (the middle of what they see).
    fn viewer(&self, client: ClientId) -> Option<(UnitId, [f32; 3])>;
    /// What happened this tick, and who it is for.
    fn take_events(&mut self, out: &mut Vec<(Reach, <Self::G as Game>::Event)>);
    /// What only this player sees, if anything.
    fn private(&self, client: ClientId) -> Option<<Self::G as Game>::Private>;
    /// The world's shared state now.
    fn shared(&self) -> <Self::G as Game>::Shared;
}
