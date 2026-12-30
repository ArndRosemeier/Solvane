//! The proving cupboard on the landing before the pantry. Something in it
//! knocks: shave and a haircut, and looks out for whoever will answer. The
//! player's knock (`Host::cupboard_party`) throws it open ([`party`]).
use super::super::*;
use super::make::{bar, flour, gilt, metal, turned, walnut, wood};
use super::{make, place};
use engine::lamps::LampId;
use solvane_base::ease::ease;
use std::f32::consts::TAU;

mod party;

/// In the landing's own metres, against its south rail: straight ahead of
/// who comes from the flour, and clear of the way west into the pantry.
const AT: Vec3 = Vec3::new(0., 0., 4.05);
const WIDE: f32 = 2.3;
const DEEP: f32 = 0.95;
const HIGH: f32 = 2.45;
/// The leaves, from the plinth to the cornice, and the window in each.
const SILL: f32 = 0.24;
const LEAF: Vec3 = Vec3::new(0.97, 1.82, 0.06);
const PANE: (f32, f32) = (1.02, 1.5);
/// The tops of the two shelves in it, and how high the dough on the lower stands.
const SHELF: f32 = 0.798;
const LOFT: f32 = 1.64;
const TALL: f32 = 0.46;

/// This near they know that somebody is there; farther off they lose heart.
const NEAR_M: f32 = 3.4;
const GONE_M: f32 = 5.5;
const REACH_M: f32 = 45.;
/// The alone knocking: three, and a long pause.
const CALL_S: f64 = 13.;
const CALL: [f32; 3] = [0., 0.42, 0.84];
/// A beat of the tune.
const BEAT_S: f32 = 0.4;

/// What they knock, in beats. The haircut first: everybody knows what comes next.
const TALK: [&[f32]; 3] = [&[0., 1., 1.5, 2., 3.], &[0., 0.5, 1.], &[0., 0.5, 1., 1.5, 2.5]];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mood {
    /// Nobody there: the clock knocks.
    Alone,
    /// They knock their phrase; so long into it.
    Asks(f32),
    /// They look out and listen, so long.
    Listens(f32),
    /// The doors are open.
    Party,
    /// A breath before the next phrase.
    Rests(f32),
}

/// What they make of the player of this seat. Pure: it is told how things
/// stand and says how many knocks come from within.
struct Talk {
    mood: Mood,
    round: usize,
}

impl Talk {
    fn new() -> Self {
        Self { mood: Mood::Alone, round: 0 }
    }

    /// `feet` from the middle of the cupboard's front, on its floor.
    fn step(&mut self, dt: f32, feet: Option<Vec3>, party: bool) -> usize {
        let away = feet.filter(|p| p.y.abs() < 3.).map_or(f32::INFINITY, |p| p.with_y(0.).length());
        let phrase = TALK[self.round % TALK.len()];
        let mut knocks = 0;
        self.mood = match self.mood {
            _ if party => Mood::Party,
            Mood::Party => {
                self.round += 1;
                Mood::Rests(6.)
            }
            Mood::Alone if away < NEAR_M => Mood::Rests(1.4),
            Mood::Alone => Mood::Alone,
            mood if away > GONE_M => {
                // One more, very small, after whoever turned away.
                knocks = usize::from(!matches!(mood, Mood::Rests(_)));
                Mood::Alone
            }
            Mood::Rests(left) if left > dt => Mood::Rests(left - dt),
            Mood::Rests(_) => Mood::Asks(0.),
            Mood::Asks(t) => {
                knocks = phrase.iter().filter(|b| (t..t + dt).contains(&(*b * BEAT_S))).count();
                if t > phrase[phrase.len() - 1] * BEAT_S + 0.25 { Mood::Listens(0.) } else { Mood::Asks(t + dt) }
            }
            // Nothing. They ask again, a little later.
            Mood::Listens(t) if t > 7. => Mood::Rests(2.5),
            Mood::Listens(t) => Mood::Listens(t + dt),
        };
        knocks
    }

    /// Somebody looks out through the windows: up when they wait for a word.
    fn peeps(&self) -> f32 {
        match self.mood {
            Mood::Listens(t) => ease(((t - 0.3) / 0.5).clamp(0., 1.)),
            Mood::Party => 1.,
            Mood::Asks(t) => 1. - ease((t / 0.25).min(1.)),
            Mood::Rests(_) | Mood::Alone => 0.,
        }
    }
}

/// How the party goes: which dance it is, and how many seconds since the knock.
#[derive(Clone, Copy)]
struct Party {
    which: u32,
    t: f32,
}

pub(super) struct Pantry {
    cast: Cast,
    /// The middle of the cupboard's foot in the world; it looks along -Z.
    at: Vec3,
    leaves: [usize; 2],
    /// All of them, the two at the windows first.
    dough: [usize; party::HOMES.len()],
    bun: usize,
    body: usize,
    talk: Talk,
    /// How far the leaves are knocked out (or in), and how fast they go.
    shake: (f32, f32),
    peep: f32,
    party: Option<Party>,
    lamp: Option<LampId>,
    steam: super::Plume,
    last: Option<f64>,
    solids: Option<engine::solids::SolidsId>,
}

fn foot(house: &Palace) -> Vec3 {
    house.origin + house.decks["pantry_door"].center + AT
}

/// A hand's breadth before the middle of its doors.
pub(in super::super) fn knocks_at(house: &Palace) -> Vec3 {
    foot(house) + Vec3::new(0., 1.2, -DEEP * 0.5 - 0.15)
}

impl Pantry {
    pub fn all(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.cast.all()
    }

    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let at = foot(house);
        let mut cast = Cast::default();
        let body = cast.add(carcase()?, place(at));
        cast.add(plate()?, place(at + Vec3::new(0., HIGH - 0.115, -DEEP * 0.5 - 0.075)).with_yaw_deg(180.));
        let leaf = |s| -> EngineResult<_> { Ok((leaf(s)?, fittings(s)?)) };
        let (left, right) = (leaf(-1.)?, leaf(1.)?);
        // The fittings are part of the leaf: they follow it by the next number.
        let leaves = [left, right].map(|(wood, brass)| {
            let k = cast.add(wood, place(at));
            cast.add(brass, place(at));
            k
        });
        let faces = [head(3)?, head(14)?];
        let dough = std::array::from_fn(|i| cast.add(faces[i % 2].clone(), place(at + party::HOMES[i].0)));
        let bun = cast.add(bun()?, place(at + Y * SHELF));
        cast.add(garland()?, place(at + Vec3::new(0., SILL + LEAF.y - 0.06, -0.24)));
        // Sacks and a spill, so that it is seen to be the flour's.
        cast.add(make::matt(make::spill(Vec2::new(0.9, 0.42), 21)?, 0.95), place(at + Vec3::new(-0.35, 0.001, -DEEP * 0.5 - 0.3)));
        let basket = prop("basket")?;
        cast.add(basket, place(at + Vec3::new(1.65, 0., 0.02)).with_yaw_deg(24.).with_scale(1.25));
        let steam = super::Plume::new(super::steam(at, 0.1).with_rate(16.).with_lifetime(0.9));
        Ok(Self { cast, at, leaves, dough, bun, body, talk: Talk::new(), shake: (0., 0.), peep: 0., party: None, lamp: None, steam, last: None, solids: None })
    }

    pub fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        if self.solids.is_none() {
            let half = Vec3::new(WIDE, HIGH, DEEP) * 0.5;
            let basket = engine::solids::Solid::cuboid(self.at + Vec3::new(1.65, 0.25, 0.02), Vec3::new(0.36, 0.25, 0.33), 0.);
            self.solids = Some(world.add_solids(vec![engine::solids::Solid::cuboid(self.at + Y * half.y, half, 0.), basket])?);
        }
        self.cast.enter(world, 4)
    }

    pub fn leave(&mut self, world: &mut World) {
        self.cast.leave(world);
        self.steam.leave(world);
        if let Some(id) = self.lamp.take() {
            world.remove_lamp(id);
        }
        if let Some(id) = self.solids.take() {
            world.remove_solids(id);
        }
    }

    pub fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        if see.eye.distance_squared(self.at) > REACH_M * REACH_M {
            if self.party.take().is_some() {
                self.pose(world, 0., None)?;
            }
            self.last = None;
            return Ok(());
        }
        let front = self.at - Z * DEEP * 0.5;
        let feet = see.who.feet.map(|p| p - self.at);
        self.celebrate(world, see, front, feet)?;
        let mut knocks = self.talk.step(see.dt, see.who.feet.map(|p| p - front), self.party.is_some());
        let now = see.now.seconds;
        if let Some(last) = self.last.replace(now) {
            let into = |s: f64| s.rem_euclid(CALL_S) as f32;
            if self.talk.mood == Mood::Alone && now - last < 1. && into(now) >= into(last) {
                knocks += CALL.iter().filter(|t| (into(last)..into(now)).contains(t)).count();
            }
        }
        for _ in 0..knocks {
            see.heard.push(("pantry_knock", front + Y * 1.2));
            self.shake.1 += 74.;
            // Every blow drives flour out under the doors.
            puff(world, front + Vec3::new(0., SILL, -0.08), 0.3, 5)?;
        }
        // A stiff hinge: out with the blow, back at once.
        let dt = see.dt.min(0.05);
        let steps = (dt / 0.008).ceil().max(1.);
        for _ in 0..steps as usize {
            let h = dt / steps;
            self.shake.1 += (-620. * self.shake.0 - 20. * self.shake.1) * h;
            self.shake.0 = (self.shake.0 + self.shake.1 * h).clamp(-2., 9.);
        }
        self.peep += (self.talk.peeps() - self.peep) * (1. - (-9. * dt).exp());
        self.pose(world, now as f32 % 600., feet)
    }

    /// Follows the party by the host's clock: what is heard, the flour, the light.
    fn celebrate(&mut self, world: &mut World, see: &mut Seen<'_>, front: Vec3, feet: Option<Vec3>) -> EngineResult<()> {
        let Some((since, which)) = see.now.cupboard else {
            self.party = None;
            return self.shine(world, 0.);
        };
        // The host's clock goes in steps: this one runs smoothly beside it.
        let was = match self.party {
            Some(p) if p.which == which && (p.t - since).abs() < 0.3 => p.t,
            // Somebody who comes later has missed what was before.
            _ if since > 0.6 => since,
            _ => -1e-3,
        };
        let t = (was + see.dt).max(0.);
        self.party = Some(Party { which, t });
        let now = |s: f32| (was..t).contains(&s) || (was < 0. && s == 0.);
        for (_, sound, push, at) in party::CUES.into_iter().filter(|c| now(c.0)) {
            see.heard.push((sound, if at.z < 0. { self.at + at } else { front + at }));
            self.shake.1 += push;
        }
        for (_, many) in party::CLOUDS.into_iter().filter(|c| now(c.0)) {
            puff(world, front + Vec3::new(0., 0.9, -0.1), 0.5, many)?;
        }
        let hands = party::hands(feet);
        if let Some(hands) = hands.filter(|_| now(crate::host::CUPBOARD_BUN_S)) {
            see.heard.push(("kitchen_plop", self.at + hands));
            puff(world, self.at + hands, 0.12, 6)?;
        }
        let bun = party::bun(t, hands);
        self.cast.show(world, self.bun, bun.is_some())?;
        let warm = bun.filter(|_| t > crate::host::CUPBOARD_BUN_S - 1.4 && hands.is_some());
        self.steam.show(world, warm.is_some())?;
        if let Some((at, _)) = warm {
            self.steam.follow(world, self.at + at + Y * 0.1)?;
        }
        self.shine(world, party::light(t))
    }

    /// The light within, while there is somebody to see it.
    fn shine(&mut self, world: &mut World, bright: f32) -> EngineResult<()> {
        if bright <= 0. {
            if let Some(id) = self.lamp.take() {
                world.remove_lamp(id);
            }
            return Ok(());
        }
        let lamp = Lamp::point(self.at + Vec3::new(0., 1.42, -0.3), rgb(255, 190, 112), 1.5 * bright, 4.5);
        match self.lamp {
            Some(id) => world.set_lamp(id, lamp),
            None => {
                self.lamp = Some(world.add_lamp(lamp)?);
                Ok(())
            }
        }
    }

    fn pose(&self, world: &mut World, t: f32, feet: Option<Vec3>) -> EngineResult<()> {
        let party = self.party.unwrap_or(Party { which: 0, t: 0. });
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            let deg = self.shake.0 + party::open(party.t, i);
            let hinge = self.at + Vec3::new(s * LEAF.x, SILL, -DEEP * 0.5 - 0.012);
            for k in [self.leaves[i], self.leaves[i] + 1] {
                self.cast.put(world, k, place(hinge).with_yaw_deg(s * deg))?;
            }
        }
        let dances = party::dances(party.t);
        for (i, k) in self.dough.into_iter().enumerate() {
            let mut p = party::pose(party.which, i, party.t);
            let bob = (t * 5.3 + 2. * i as f32).sin();
            let look = 9. * (t * 0.9 + i as f32).sin();
            let mut size = Vec3::new(0.6, TALL, 0.5) * if i < 2 { 1. } else { party::HOMES[i].1 };
            if i < 2 {
                // At the window until the doors are open.
                let low = Vec3::new(p.at.x * 0.92, 0.62, 0.02);
                let up = Vec3::new(p.at.x * 0.92, 1.12 + 0.02 * bob, -0.14);
                p.at = low.lerp(up, self.peep).lerp(p.at, dances);
            }
            size *= Vec3::new(1. - 0.02 * bob - 0.45 * p.tall, 1. + 0.05 * bob + p.tall, 1. - 0.45 * p.tall);
            let place = place(self.at + p.at).with_yaw_deg(180. + look + p.turn).with_roll_deg(p.lean + 5. * bob * (1. - dances));
            self.cast.put(world, k, place.with_stretch(size))?;
        }
        if let Some((at, turn)) = party::bun(party.t, party::hands(feet)) {
            self.cast.put(world, self.bun, place(self.at + at).with_yaw_deg(turn * 0.3).with_pitch_deg(turn))?;
        }
        // The whole of it gives a little.
        self.cast.put(world, self.body, place(self.at).with_pitch_deg(-0.05 * self.shake.0))
    }
}

fn carcase() -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let (w, d) = (WIDE * 0.5, DEEP * 0.5);
    let dark = rgb(58, 40, 30);
    for s in [-1., 1.] {
        m.add_box(Vec3::new(s * (w - 0.075), HIGH * 0.5, 0.02), Vec3::new(0.15, HIGH - 0.1, DEEP - 0.04), walnut())?;
        turned(&mut m, Vec3::new(s * (w - 0.075), 0.1, -d - 0.012), &[(0., 0.), (0.07, 0.), (0.07, 0.1), (0.045, 0.16), (0.045, HIGH - 0.6), (0.07, HIGH - 0.52), (0.07, HIGH - 0.42), (0., HIGH - 0.42)], 14, walnut())?;
    }
    m.add_box(Vec3::new(0., 0.1, 0.), Vec3::new(WIDE + 0.08, 0.2, DEEP + 0.1), walnut())?;
    m.add_box(Vec3::new(0., 0.215, 0.), Vec3::new(WIDE - 0.31, 0.05, DEEP - 0.05), rgb(156, 108, 72))?;
    m.add_box(Vec3::new(0., HIGH * 0.5, d - 0.04), Vec3::new(WIDE - 0.29, HIGH - 0.12, 0.06), dark)?;
    m.add_box(Vec3::new(0., SILL + LEAF.y + 0.16, 0.), Vec3::new(WIDE - 0.02, 0.3, DEEP + 0.06), walnut())?;
    for (y, out, high) in [(HIGH + 0.0, 0.1, 0.08), (HIGH + 0.075, 0.2, 0.075), (HIGH + 0.14, 0.12, 0.06)] {
        m.add_box(Vec3::new(0., y, 0.), Vec3::new(WIDE + out, high, DEEP + out), walnut())?;
    }
    // The shelves they live on: behind the windows' lower edge, and above them.
    m.add_box(Vec3::new(0., SHELF - 0.018, 0.1), Vec3::new(WIDE - 0.3, 0.035, DEEP - 0.3), rgb(156, 108, 72))?;
    m.add_box(Vec3::new(0., LOFT - 0.015, 0.2), Vec3::new(WIDE - 0.3, 0.028, DEEP - 0.5), rgb(156, 108, 72))?;
    wood(m)
}

/// The words over the doors, on brass.
fn plate() -> EngineResult<PreparedMesh> {
    let mut m = Inscription::new(SignFont::Noble, 1.7, 0.2).raised("PLEASE KNOCK", 0.012, rgb(255, 222, 150))?;
    m.set_surface_material(SurfaceMaterial { metallic: 0.5, roughness: 0.35, emission: 0.25, ..Default::default() });
    Ok(m.prepare())
}

/// A leaf that hangs by its outer edge from the origin, `s` its side: a frame
/// of planks round a barred window.
fn leaf(s: f32) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let tone = |k: f32| rgb((158. * k) as u8, (110. * k) as u8, (74. * k) as u8);
    let (w, h, t) = (LEAF.x - 0.012, LEAF.y, LEAF.z);
    let (low, high) = (PANE.0 - SILL, PANE.1 - SILL);
    let edge = 0.17;
    let mut board = |x: (f32, f32), y: (f32, f32), z: f32, thick: f32, k: f32| {
        let c = Vec3::new(-s * (x.0 + x.1) * 0.5, (y.0 + y.1) * 0.5, z);
        m.add_box(c, Vec3::new(x.1 - x.0, y.1 - y.0, thick), tone(k))
    };
    board((0.006, edge), (0., h), 0., t, 1.)?;
    board((w - edge, w), (0., h), 0., t, 0.96)?;
    board((edge - 0.004, w - edge + 0.004), (0., 0.2), 0., t - 0.008, 1.05)?;
    board((edge - 0.004, w - edge + 0.004), (low - 0.09, low), 0., t - 0.008, 1.)?;
    board((edge - 0.004, w - edge + 0.004), (high, h), 0., t - 0.008, 0.93)?;
    // Upright planks fill what is under the window.
    let inner = w - 2. * edge;
    for i in 0..4 {
        let x = edge + inner * i as f32 / 4.;
        board((x + 0.002, x + inner / 4. - 0.002), (0.19, low - 0.08), 0.008 + 0.003 * (i % 2) as f32, 0.03, 0.84 + 0.07 * ((i * 3) % 4) as f32)?;
    }
    wood(m)
}

fn fittings(s: f32) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let front = -LEAF.z * 0.5;
    let w = LEAF.x - 0.012;
    let (low, high) = (PANE.0 - SILL, PANE.1 - SILL);
    for y in [0.1, LEAF.y - 0.14] {
        m.add_box(Vec3::new(-s * 0.31, y, front - 0.007), Vec3::new(0.6, 0.055, 0.016), gilt())?;
        for x in [0.08, 0.3, 0.55] {
            turned_flat(&mut m, Vec3::new(-s * x, y, front - 0.012), 0.016)?;
        }
    }
    for i in 1..4 {
        let x = -s * (0.17 + (w - 0.34) * i as f32 / 4.);
        bar(&mut m, Vec3::new(x, low - 0.02, 0.), Vec3::new(x, high + 0.02, 0.), 0.011, gilt())?;
    }
    // The ring to pull it by, near the middle.
    let ring = Vec3::new(-s * (w - 0.085), low - 0.16, front - 0.03);
    turned_flat(&mut m, ring + Vec3::new(0., 0.06, 0.02), 0.03)?;
    crate::towns::canopy::carving::hoop(&mut m, ring, 0.06, 0.009, Quat::from_rotation_x(TAU / 4.), gilt())?;
    metal(m)
}

/// The round head of a nail in the leaf's front.
fn turned_flat(m: &mut Mesh, at: Vec3, r: f32) -> EngineResult<()> {
    let mut nail = Mesh::new();
    turned(&mut nail, Vec3::ZERO, &[(0., 0.), (r, 0.), (r * 0.8, r * 0.55), (0., r * 0.8)], 10, gilt())?;
    make::lay(m, &nail, Quat::from_rotation_x(-TAU / 4.), at)
}

/// One of those within: a lump of dough with two raisins, looking along +Z. A
/// metre each way, like all dough.
fn head(seed: u64) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    turned(&mut m, Vec3::ZERO, &[(0., 0.), (0.34, 0.), (0.47, 0.16), (0.5, 0.4), (0.44, 0.68), (0.3, 0.88), (0.13, 0.98), (0., 1.)], 26, rgb(246, 226, 188))?;
    let raisin = rgb(52, 30, 34);
    let wide = 0.17 + 0.012 * (seed % 3) as f32;
    for s in [-1., 1.] {
        let eye = Vec3::new(s * wide, 0.62, 0.405);
        m.append_translated(&Mesh::ball(eye, 0.062, raisin)?, Vec3::ZERO)?;
        m.append_translated(&Mesh::ball(eye + Vec3::new(s * 0.012 - 0.02, 0.03, 0.045), 0.017, rgb(255, 250, 240))?, Vec3::ZERO)?;
    }
    // A mouth as round as a thumb pressed into dough.
    m.append_translated(&Mesh::ball(Vec3::new(0., 0.44, 0.462), 0.042, rgb(150, 92, 74))?, Vec3::ZERO)?;
    Ok(make::matt(m, 0.7))
}

/// Flour in the air.
fn puff(world: &mut World, at: Vec3, size: f32, many: u32) -> EngineResult<()> {
    let puff = ParticleEmitter::dust(at, size, flour()).with_burst_count(many).with_velocity(Vec3::new(0., 0.12, -0.5)).with_lifetime(1.6);
    world.particles_mut().burst(puff)
}

/// A bun fresh out of the oven, cut crosswise on top.
fn bun() -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let line = [(0., 0.), (0.062, 0.), (0.086, 0.016), (0.09, 0.038), (0.078, 0.064), (0.05, 0.084), (0.02, 0.092), (0., 0.093)];
    turned(&mut m, Vec3::ZERO, &line, 24, rgb(208, 138, 66))?;
    for turn in [45f32, 135.] {
        let (s, c) = turn.to_radians().sin_cos();
        let dir = Vec3::new(c, 0., s);
        bar(&mut m, dir * -0.046 + Y * 0.083, dir * 0.046 + Y * 0.083, 0.0075, rgb(250, 226, 176))?;
    }
    Ok(make::matt(m, 0.45))
}

/// Small lights on a string along the top, for when the doors are open.
fn garland() -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let at = |x: f32| Vec3::new(x, -0.1 * (1. - (x * 3.2).cos().abs()), 0.);
    let half = WIDE * 0.5 - 0.17;
    for i in 0..15 {
        let x = half * (i as f32 / 7. - 1.);
        let glow = [rgb(255, 206, 120), rgb(255, 150, 96), rgb(150, 224, 214)][i % 3];
        m.append_translated(&Mesh::ball(at(x) - Y * 0.012, 0.017, glow)?, Vec3::ZERO)?;
        if i > 0 {
            bar(&mut m, at(x - half / 7.), at(x), 0.0025, rgb(120, 82, 50))?;
        }
    }
    m.smooth_normals(50.);
    m.set_surface_material(SurfaceMaterial { roughness: 0.6, emission: 2.6, ..Default::default() });
    Ok(m.prepare())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "slow: paints the grain of its wood and metal first"]
    fn every_part_of_the_cupboard_looks_outwards() {
        for (name, m) in [("carcase", carcase()), ("plate", plate()), ("leaf", leaf(1.)), ("other leaf", leaf(-1.)), ("fittings", fittings(1.)), ("other fittings", fittings(-1.)), ("head", head(3)), ("bun", bun()), ("garland", garland())] {
            assert!(engine::inside_out::find(m.unwrap().built()).is_empty(), "{name}");
        }
    }

    #[test]
    fn they_ask_whoever_comes_and_look_out_for_an_answer() {
        let mut talk = Talk::new();
        let run = |talk: &mut Talk, seconds: f32, feet: Vec3, party: bool| (0..(seconds * 60.) as usize).map(|_| talk.step(1. / 60., Some(feet), party)).sum::<usize>();
        let before = Vec3::new(0.2, 0., -1.5);
        assert_eq!(run(&mut talk, 3.4, before, false), 5, "shave and a haircut");
        assert!(run(&mut talk, 1.5, before, false) == 0 && talk.peeps() == 1.);
        run(&mut talk, 1., before, true);
        assert_eq!(talk.mood, Mood::Party);
        assert_eq!(run(&mut talk, 9., before, false), TALK[1].len(), "they ask for more");
        assert_eq!(run(&mut talk, 1., before - Z * 9., false), 1, "a last one after who goes");
        assert_eq!(talk.mood, Mood::Alone);
    }
}
