//! The proving cupboard on the landing before the pantry. Something in it
//! knocks. Whoever stands before it and waits, or jumps, knocks back, and a
//! small conversation begins: shave and a haircut, two bits.
use super::super::*;
use super::make::{bar, flour, gilt, metal, turned, walnut, wood};
use super::{make, place};
use solvane_base::ease::ease;
use std::f32::consts::TAU;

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

/// This near they know that somebody is there; farther off they lose heart.
const NEAR_M: f32 = 3.4;
const GONE_M: f32 = 5.5;
const REACH_M: f32 = 45.;
/// The alone knocking: three, and a long pause.
const CALL_S: f64 = 13.;
const CALL: [f32; 3] = [0., 0.42, 0.84];
/// A beat of the tune.
const BEAT_S: f32 = 0.4;

/// What they knock, in beats, and how many knocks they want for it.
struct Phrase {
    asks: &'static [f32],
    wants: &'static [f32],
}

/// The haircut first: everybody knows what comes next. Then they try one of
/// their own, and the last time they do the answer themselves, too.
const TALK: [Phrase; 4] = [
    Phrase { asks: &[0., 1., 1.5, 2., 3.], wants: &[0., 1.] },
    Phrase { asks: &[0., 0.5, 1.], wants: &[0., 0.5, 1.] },
    Phrase { asks: &[0., 1., 1.5, 2., 3.], wants: &[0., 1.] },
    Phrase { asks: &[0., 0.5, 1., 1.5, 2.5], wants: &[0., 0.5] },
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mood {
    /// Nobody there: the clock knocks.
    Alone,
    /// They knock their phrase; so long into it.
    Asks(f32),
    /// They listen; so long, and how many knocks came.
    Listens(f32, usize),
    /// The player's hand knocks by itself; so long into it.
    Answers(f32),
    /// They are beside themselves, and one looks out.
    Glad(f32),
    /// A breath before the next phrase.
    Rests(f32),
}

/// The conversation with the player of this seat. Pure: it is told how things
/// stand and says who knocks.
struct Talk {
    mood: Mood,
    round: usize,
    still_s: f32,
    aloft: bool,
    last: Option<Vec3>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Knock {
    Inside,
    Outside,
    Hatch,
}

impl Talk {
    fn new() -> Self {
        Self { mood: Mood::Alone, round: 0, still_s: 0., aloft: false, last: None }
    }

    /// `feet` from the middle of the cupboard's front, on its floor.
    fn step(&mut self, dt: f32, feet: Option<Vec3>, knocks: &mut Vec<Knock>) {
        let away = feet.map_or(f32::INFINITY, |p| if p.y.abs() < 3. { p.with_y(0.).length() } else { f32::INFINITY });
        let landed = self.watch(dt, feet);
        if away > GONE_M && self.mood != Mood::Alone {
            // One more, very small, after whoever turned away.
            if !matches!(self.mood, Mood::Rests(_)) {
                knocks.push(Knock::Inside);
            }
            self.mood = Mood::Alone;
            return;
        }
        let phrase = &TALK[self.round % TALK.len()];
        let passed = |beats: &[f32], from: f32, to: f32| beats.iter().filter(|b| (from..to).contains(&(*b * BEAT_S))).count();
        let end = |beats: &[f32]| beats[beats.len() - 1] * BEAT_S;
        self.mood = match self.mood {
            Mood::Alone if away < NEAR_M => Mood::Rests(1.4),
            Mood::Alone => Mood::Alone,
            Mood::Rests(left) if left > dt => Mood::Rests(left - dt),
            Mood::Rests(_) => Mood::Asks(0.),
            Mood::Asks(t) => {
                knocks.extend(vec![Knock::Inside; passed(phrase.asks, t, t + dt)]);
                if t > end(phrase.asks) + 0.25 { Mood::Listens(0., 0) } else { Mood::Asks(t + dt) }
            }
            Mood::Listens(t, n) => {
                let n = n + usize::from(landed);
                if landed {
                    knocks.push(Knock::Outside);
                }
                if n >= phrase.wants.len() {
                    Mood::Glad(0.)
                } else if n == 0 && self.still_s > 1.2 && t > 0.7 && away < 2.6 {
                    Mood::Answers(0.)
                } else if t > 7. {
                    // Nothing. They ask again, a little later.
                    Mood::Rests(2.5)
                } else {
                    Mood::Listens(t + dt, n)
                }
            }
            Mood::Answers(t) => {
                knocks.extend(vec![Knock::Outside; passed(phrase.wants, t, t + dt)]);
                if t > end(phrase.wants) + 0.3 { Mood::Glad(0.) } else { Mood::Answers(t + dt) }
            }
            Mood::Glad(t) => {
                // A drumming of small fists, then the leaf goes open a hand's breadth.
                knocks.extend(vec![Knock::Inside; passed(&[1., 1.35, 1.7, 2., 2.3, 2.6], t, t + dt)]);
                knocks.extend(vec![Knock::Hatch; passed(&[4.], t, t + dt)]);
                knocks.extend(vec![Knock::Inside; passed(&[14.6], t, t + dt)]);
                if t > 6.4 {
                    self.round += 1;
                    Mood::Rests(4.5)
                } else {
                    Mood::Glad(t + dt)
                }
            }
        };
    }

    /// True when a jump ends. Keeps how long the feet have stood still.
    fn watch(&mut self, dt: f32, feet: Option<Vec3>) -> bool {
        let Some(p) = feet else {
            (self.still_s, self.aloft, self.last) = (0., false, None);
            return false;
        };
        let moved = self.last.replace(p).is_none_or(|was| was.distance(p) > 0.25 * dt.max(1e-3));
        self.still_s = if moved { 0. } else { self.still_s + dt };
        let landed = self.aloft && p.y < 0.12;
        self.aloft = p.y > 0.35 || (self.aloft && !landed);
        landed
    }

    /// How far the right leaf stands open, 0 to 1.
    fn open(&self) -> f32 {
        let Mood::Glad(t) = self.mood else { return 0. };
        let shut = 14.6 * BEAT_S;
        ease(((t - 4. * BEAT_S) / 0.35).clamp(0., 1.)) * (1. - ((t - shut + 0.12) / 0.12).clamp(0., 1.))
    }

    /// Somebody looks out through the windows: up when they wait for a word.
    fn peeps(&self) -> f32 {
        match self.mood {
            Mood::Listens(t, _) => ease(((t - 0.3) / 0.5).clamp(0., 1.)),
            Mood::Answers(_) | Mood::Glad(_) => 1.,
            Mood::Asks(t) => 1. - ease((t / 0.25).min(1.)),
            Mood::Rests(_) | Mood::Alone => 0.,
        }
    }
}

pub(super) struct Pantry {
    cast: Cast,
    /// The middle of the cupboard's foot in the world; it looks along -Z.
    at: Vec3,
    leaves: [usize; 2],
    heads: [usize; 2],
    body: usize,
    talk: Talk,
    /// How far the leaves are knocked out (or in), and how fast they go.
    shake: (f32, f32),
    peep: f32,
    last: Option<f64>,
    solids: Option<engine::solids::SolidsId>,
}

impl Pantry {
    pub fn all(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.cast.all()
    }

    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let at = house.origin + house.decks["pantry_door"].center + AT;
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
        let heads = [cast.add(head(3)?, place(at + Y)), cast.add(head(14)?, place(at + Y))];
        // Sacks and a spill, so that it is seen to be the flour's.
        cast.add(make::matt(make::spill(Vec2::new(0.9, 0.42), 21)?, 0.95), place(at + Vec3::new(-0.35, 0.001, -DEEP * 0.5 - 0.3)));
        let basket = prop("basket")?;
        cast.add(basket, place(at + Vec3::new(1.65, 0., 0.02)).with_yaw_deg(24.).with_scale(1.25));
        Ok(Self { cast, at, leaves, heads, body, talk: Talk::new(), shake: (0., 0.), peep: 0., last: None, solids: None })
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
        if let Some(id) = self.solids.take() {
            world.remove_solids(id);
        }
    }

    pub fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        if see.eye.distance_squared(self.at) > REACH_M * REACH_M {
            self.last = None;
            return Ok(());
        }
        let front = self.at - Z * DEEP * 0.5;
        let mut knocks = vec![];
        self.talk.step(see.dt, see.who.feet.map(|p| p - front), &mut knocks);
        let now = see.now.seconds;
        if let Some(last) = self.last.replace(now) {
            let into = |s: f64| s.rem_euclid(CALL_S) as f32;
            if self.talk.mood == Mood::Alone && now - last < 1. && into(now) >= into(last) {
                knocks.extend(CALL.iter().filter(|t| (into(last)..into(now)).contains(t)).map(|_| Knock::Inside));
            }
        }
        for knock in knocks {
            let (sound, push) = match knock {
                Knock::Inside => ("pantry_knock", 74.),
                Knock::Outside => ("pantry_answer", -48.),
                Knock::Hatch => ("pantry_hatch", 0.),
            };
            see.heard.push((sound, front + Y * 1.2));
            self.shake.1 += push;
            if knock == Knock::Inside {
                // Every blow drives flour out under the doors.
                let puff = ParticleEmitter::dust(front + Vec3::new(0., SILL, -0.08), 0.3, flour()).with_burst_count(5).with_velocity(Vec3::new(0., 0.12, -0.5)).with_lifetime(1.6);
                world.particles_mut().burst(puff)?;
            }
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
        self.pose(world, now as f32 % 600.)
    }

    fn pose(&self, world: &mut World, t: f32) -> EngineResult<()> {
        let open = self.talk.open();
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            // The right one of the two is the one that goes open.
            let deg = self.shake.0 + if i == 1 { 34. * open } else { 0. };
            let hinge = self.at + Vec3::new(s * LEAF.x, SILL, -DEEP * 0.5 - 0.012);
            for k in [self.leaves[i], self.leaves[i] + 1] {
                self.cast.put(world, k, place(hinge).with_yaw_deg(s * deg))?;
            }
            let bob = (t * 5.3 + 2. * i as f32).sin();
            let low = Vec3::new(s * 0.46, 0.62, 0.02);
            let up = Vec3::new(s * 0.46 - 0.12 * open * s, 1.12 + 0.02 * bob, -0.14 - if i == 1 { 0.3 * open } else { 0. });
            let head = place(self.at + low.lerp(up, self.peep)).with_yaw_deg(180. + 9. * (t * 0.9 + i as f32).sin()).with_roll_deg(5. * bob);
            self.cast.put(world, self.heads[i], head.with_stretch(Vec3::new(0.6 - 0.02 * bob, 0.46 + 0.03 * bob, 0.5)))?;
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
    // A shelf with loaves behind the windows' lower edge.
    m.add_box(Vec3::new(0., 0.78, 0.1), Vec3::new(WIDE - 0.3, 0.035, DEEP - 0.3), rgb(156, 108, 72))?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "slow: paints the grain of its wood and metal first"]
    fn every_part_of_the_cupboard_looks_outwards() {
        for (name, m) in [("carcase", carcase()), ("plate", plate()), ("leaf", leaf(1.)), ("other leaf", leaf(-1.)), ("fittings", fittings(1.)), ("other fittings", fittings(-1.)), ("head", head(3))] {
            assert!(engine::inside_out::find(m.unwrap().built()).is_empty(), "{name}");
        }
    }

    fn run(talk: &mut Talk, seconds: f32, feet: impl Fn(f32) -> Vec3) -> Vec<Knock> {
        let mut heard = vec![];
        for i in 0..(seconds * 60.) as usize {
            talk.step(1. / 60., Some(feet(i as f32 / 60.)), &mut heard);
        }
        heard
    }
    const BEFORE: Vec3 = Vec3::new(0.2, 0., -1.5);

    #[test]
    fn who_waits_before_the_door_knocks_back_and_makes_them_glad() {
        let mut talk = Talk::new();
        // Rest, five knocks, a wait, two bits, a drumming.
        let heard = run(&mut talk, 6.5, |_| BEFORE);
        assert_eq!(&heard[..5], [Knock::Inside; 5]);
        assert_eq!(&heard[5..7], [Knock::Outside; 2]);
        assert!(heard.contains(&Knock::Hatch), "{heard:?}");
    }

    #[test]
    fn jumps_are_knocks_and_who_goes_is_let_go() {
        let mut talk = Talk::new();
        run(&mut talk, 3.1, |t| BEFORE + X * t * 0.4);
        assert!(matches!(talk.mood, Mood::Listens(..)), "{:?}", talk.mood);
        let hops = |t: f32| BEFORE + X * (1.2 - t * 0.4) + Y * (0.9 * (t * 4.).sin()).max(0.);
        let heard = run(&mut talk, 2.6, hops);
        assert_eq!(heard.iter().filter(|k| **k == Knock::Outside).count(), 2);
        assert!(matches!(talk.mood, Mood::Glad(_)), "{:?}", talk.mood);
        run(&mut talk, 0.1, |_| BEFORE - Z * 9.);
        assert_eq!(talk.mood, Mood::Alone);
    }
}
