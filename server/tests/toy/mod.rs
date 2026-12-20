//! A small world for the server's tests: mobs that stand, walk and turn,
//! players who walk by intent and hit each other, coin as private data.

use solvane_server::{
    ClientId, Game, Live, Motion, Reach, Reader, Simulation, UnitId, Wire, WireError, Writer,
};
use std::collections::BTreeMap;

/// The game the views speak: the world itself.
pub type Toy = World;

#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    pub kind: u8,
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub hp: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Hit { unit: UnitId, amount: u32 },
    Bell,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Intent {
    Walk { heading: f32, speed: f32 },
    Hit { unit: UnitId },
    Ring,
}

impl Wire for Info {
    fn put(&self, w: &mut Writer) {
        w.u8(self.kind);
        w.str(&self.name);
    }
    fn take(r: &mut Reader) -> Result<Self, WireError> {
        Ok(Info {
            kind: r.u8()?,
            name: r.str(64)?,
        })
    }
}

impl Wire for State {
    fn put(&self, w: &mut Writer) {
        w.varint(u64::from(self.hp));
    }
    fn take(r: &mut Reader) -> Result<Self, WireError> {
        Ok(State { hp: r.take()? })
    }
}

impl Wire for Event {
    fn put(&self, w: &mut Writer) {
        match self {
            Event::Hit { unit, amount } => {
                w.u8(1);
                unit.put(w);
                w.varint(u64::from(*amount));
            }
            Event::Bell => w.u8(2),
        }
    }
    fn take(r: &mut Reader) -> Result<Self, WireError> {
        match r.u8()? {
            1 => Ok(Event::Hit {
                unit: r.take()?,
                amount: r.take()?,
            }),
            2 => Ok(Event::Bell),
            _ => Err(WireError("unknown event")),
        }
    }
}

impl Wire for Intent {
    fn put(&self, w: &mut Writer) {
        match self {
            Intent::Walk { heading, speed } => {
                w.u8(1);
                w.f32(*heading);
                w.f32(*speed);
            }
            Intent::Hit { unit } => {
                w.u8(2);
                unit.put(w);
            }
            Intent::Ring => w.u8(3),
        }
    }
    fn take(r: &mut Reader) -> Result<Self, WireError> {
        match r.u8()? {
            1 => Ok(Intent::Walk {
                heading: r.f32()?,
                speed: r.f32()?,
            }),
            2 => Ok(Intent::Hit { unit: r.take()? }),
            3 => Ok(Intent::Ring),
            _ => Err(WireError("unknown intent")),
        }
    }
}

impl Game for World {
    type Character = String;
    type Intent = Intent;
    type Info = Info;
    type State = State;
    type Event = Event;
    type Private = u32;
    /// How often the bell has rung.
    type Shared = u32;
}

/// splitmix64: the same world from the same seed.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

pub struct Body {
    pub motion: Motion,
    pub hp: u32,
    pub info: Info,
    /// Seconds until a mob changes what it does.
    pub timer: f32,
    pub player: Option<ClientId>,
    /// Counts up when the id is given to another mob.
    pub life: u32,
}

pub struct World {
    pub bodies: BTreeMap<UnitId, Body>,
    pub players: BTreeMap<ClientId, (UnitId, u32)>,
    events: Vec<(Reach, Event)>,
    rng: Rng,
    next: u32,
    /// Where players appear, and the share of the time a mob walks (0 to 1).
    pub spawn: [f32; 3],
    pub busy: f32,
    pub bells: u32,
}

impl World {
    /// `mobs` mobs over a square `size` metres wide round the origin.
    pub fn new(mobs: usize, size: f32, busy: f32, seed: u64) -> World {
        let mut w = World {
            bodies: BTreeMap::new(),
            players: BTreeMap::new(),
            events: vec![],
            rng: Rng(seed),
            next: 0,
            spawn: [0.0; 3],
            busy,
            bells: 0,
        };
        for i in 0..mobs {
            let pos = [
                (w.rng.unit() - 0.5) * size,
                0.0,
                (w.rng.unit() - 0.5) * size,
            ];
            let yaw = w.rng.unit() * 360.0;
            let timer = w.rng.unit() * 4.0;
            w.add(Body {
                motion: Motion::standing(pos, yaw),
                hp: 100,
                info: Info {
                    kind: 1,
                    name: format!("mob {i}"),
                },
                timer,
                player: None,
                life: 0,
            });
        }
        w
    }

    fn add(&mut self, b: Body) -> UnitId {
        self.next += 1;
        let id = UnitId(self.next);
        self.bodies.insert(id, b);
        id
    }

    /// The true motion of a unit (for comparing with what a client shows).
    pub fn truth(&self, u: UnitId) -> Motion {
        self.bodies[&u].motion
    }

    /// Gives a mob's id to another mob somewhere else, as a camp that goes
    /// to sleep hands its slots to the next camp to wake.
    pub fn recycle(&mut self, u: UnitId, name: &str, pos: [f32; 3]) {
        let b = self.bodies.get_mut(&u).unwrap();
        b.life += 1;
        b.info.name = name.to_string();
        b.hp = 100;
        b.motion = Motion::standing(pos, 0.0);
    }

    /// Where a player's unit stands.
    pub fn viewer_pos(&self, c: ClientId) -> [f32; 3] {
        self.bodies[&self.players[&c].0].motion.pos
    }

    /// Puts a player's unit somewhere at once.
    pub fn put(&mut self, c: ClientId, pos: [f32; 3]) {
        let u = self.players[&c].0;
        self.bodies.get_mut(&u).unwrap().motion.pos = pos;
    }
}

impl Simulation for World {
    type G = World;

    fn join(&mut self, client: ClientId, name: &str, character: String) -> Result<(), String> {
        if character == "banned" {
            return Err("Not you.".into());
        }
        let u = self.add(Body {
            motion: Motion::standing(self.spawn, 0.0),
            hp: 100,
            info: Info {
                kind: 0,
                name: name.into(),
            },
            timer: f32::INFINITY,
            player: Some(client),
            life: 0,
        });
        self.players.insert(client, (u, 10));
        Ok(())
    }

    fn leave(&mut self, client: ClientId) {
        if let Some((u, _)) = self.players.remove(&client) {
            self.bodies.remove(&u);
        }
    }

    fn intent(&mut self, client: ClientId, intent: Intent) {
        let Some(&(me, _)) = self.players.get(&client) else {
            return;
        };
        match intent {
            Intent::Walk { heading, speed } => {
                let m = &mut self.bodies.get_mut(&me).unwrap().motion;
                m.heading_deg = heading;
                m.yaw_deg = heading;
                m.speed = speed;
            }
            Intent::Hit { unit } => {
                if let Some(b) = self.bodies.get_mut(&unit) {
                    b.hp = b.hp.saturating_sub(7);
                    self.events
                        .push((Reach::Unit(unit), Event::Hit { unit, amount: 7 }));
                    self.players.get_mut(&client).unwrap().1 += 1;
                }
            }
            Intent::Ring => {
                self.bells += 1;
                self.events.push((Reach::Everyone, Event::Bell));
            }
        }
    }

    fn step(&mut self, dt: f32) {
        let busy = self.busy;
        for b in self.bodies.values_mut() {
            b.motion.pos = b.motion.predict(dt);
            if b.player.is_some() {
                continue;
            }
            b.timer -= dt;
            if b.timer <= 0.0 {
                if self.rng.unit() < busy {
                    b.motion.heading_deg = self.rng.unit() * 360.0;
                    b.motion.yaw_deg = b.motion.heading_deg;
                    b.motion.speed = 1.5 + self.rng.unit() * 2.5;
                } else {
                    b.motion.speed = 0.0;
                }
                b.timer = 2.0 + self.rng.unit() * 6.0;
            }
        }
    }

    fn units(&self, out: &mut Vec<Live>) {
        out.extend(self.bodies.iter().map(|(u, b)| Live {
            unit: *u,
            life: b.life,
            motion: b.motion,
            wide: false,
        }));
    }

    fn info(&self, unit: UnitId) -> Info {
        self.bodies[&unit].info.clone()
    }

    fn state(&self, unit: UnitId) -> State {
        State {
            hp: self.bodies[&unit].hp,
        }
    }

    fn viewer(&self, client: ClientId) -> Option<(UnitId, [f32; 3])> {
        let (u, _) = self.players.get(&client)?;
        Some((*u, self.bodies[u].motion.pos))
    }

    fn take_events(&mut self, out: &mut Vec<(Reach, Event)>) {
        out.append(&mut self.events);
    }

    fn shared(&self) -> u32 {
        self.bells
    }

    fn private(&self, client: ClientId) -> Option<u32> {
        self.players.get(&client).map(|p| p.1)
    }
}
