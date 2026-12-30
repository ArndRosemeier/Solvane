//! Blue roses that turn their heads after whoever comes by and snap at them.
//! They reach a hand's breadth and no farther, and after it they look
//! somewhere else, as if it had been the wind.
use super::*;
use engine::MaterialMaps;
use std::sync::Arc;
use supple::{along, lean, Hang, Puppets, Skin, Supple};

/// Pots of them, from the middle of the room, and how they stand turned.
const BEDS: [(f32, f32, f32); 5] = [(13.2, -4.6, 0.), (13.2, 4.6, 180.), (8.3, -13., 90.), (-8.3, 13., 270.), (-13.6, 0.8, 30.)];
const EACH: usize = 5;
/// It notices somebody this near, and snaps at who is this near (m).
const SEES_M: f32 = 4.2;
const SNAPS_M: f32 = 2.1;
const LUNGE_M: f32 = 0.27;
/// How long a snap takes, and how long it is innocent afterwards (s).
const SNAP_S: f32 = 0.62;
const LOOKS_AWAY_S: f32 = 2.6;

/// The stem as it was made; every rose bends it its own way.
fn stem_rest() -> Hang {
    [Vec3::ZERO, Y * 0.5, Y * 1.0, Y * 1.4]
}

/// Bark, thorns and leaves in threes.
fn stem() -> Arc<AnimatedModel> {
    let maps = MaterialMaps { roughness: 0.62, ..Default::default() };
    let mut m = Supple::new(None, maps).both_sides();
    let (hang, handles) = (stem_rest(), m.handles());
    let mut rng = Rng::new(0x705e);
    m.tube(
        &hang,
        handles,
        &Skin {
            sides: 7,
            rings: 22,
            radius: &|t, a| (0.019 - 0.009 * t) * (1. + 0.14 * (a * 3. + t * 21.).sin()),
            color: &|t| rgb(74, 58, 40).lerp(rgb(70, 112, 58), smoothstep(0.1, 0.55, t)),
        },
    );
    for i in 0..15 {
        let t = 0.08 + 0.058 * i as f32;
        let out = Quat::from_rotation_y(i as f32 * 2.4) * X;
        let foot = along(&hang, t) + out * (0.016 - 0.008 * t);
        m.twig(&[foot - out * 0.004, foot + out * 0.026 - Y * 0.007], t, handles, &Skin {
            sides: 4,
            rings: 1,
            radius: &|t, _| 0.007 * (1. - t) + 0.0004,
            color: &|t| rgb(120, 62, 50).lerp(rgb(206, 170, 130), t),
        });
    }
    for i in 0..9 {
        let t = 0.16 + 0.082 * i as f32;
        let out = Quat::from_rotation_y(i as f32 * 2.4 + 1.1) * X;
        let foot = along(&hang, t) + out * 0.01;
        let stalk = 0.09 + 0.03 * rng.unit();
        let up = (Y + out * 0.35).normalize();
        let end = foot + (out + Y * 0.45) * stalk;
        m.twig(&[foot, foot.lerp(end, 0.5) + Y * 0.008, end], t, handles, &Skin {
            sides: 4,
            rings: 2,
            radius: &|_, _| 0.0035,
            color: &|_| rgb(84, 116, 62),
        });
        let green = rgb(36, 84, 46).lerp(rgb(64, 108, 52), rng.unit());
        let side = out.cross(Y);
        let long = 0.15 + 0.05 * rng.unit();
        m.leaf(end, out * long + Y * 0.02, up, t, handles, green);
        for s in [-1., 1.] {
            let foot = foot.lerp(end, 0.62);
            m.leaf(foot, (side * s * 0.85 + out * 0.5).normalize() * long * 0.8, up, t, handles, green);
        }
    }
    m.finish()
}

/// Where a petal lies: `a` across (-1 to 1), `s` along. The bloom looks to +Z.
/// `shut` 0 is a full rose, 1 the same with its mouth closed.
fn petal(ring: usize, phi: f32, a: f32, s: f32, shut: f32) -> Vec3 {
    let (long, tilt) = [(0.105, 9.), (0.125, 24.), (0.145, 42.), (0.16, 62.), (0.165, 84.)][ring];
    // Shut it is a pointed bud: the outer petals lie on the inner ones.
    let tilt = f32::to_radians(tilt + (7. + 5. * ring as f32 - tilt) * shut);
    let curl = tilt * (0.45 + 0.75 * s) + 0.55 * (1. - shut) * s * s * (0.2 + 0.2 * ring as f32);
    let belly = 0.030 * (PI * s.powf(0.8)).sin() * (1. + 0.4 * shut);
    let r = 0.010 + 0.0035 * ring as f32 + long * s * curl.sin() + belly;
    let h = long * s * curl.cos() * (1. + 0.12 * shut) - 0.004 * ring as f32;
    let wide = long * [0.62, 0.60, 0.56, 0.52, 0.50][ring] * (PI * (0.1 + 0.76 * s)).sin().powf(0.55);
    let round = phi + a * (wide / (r + 0.022)).min(1.5) * (1. - 0.35 * shut);
    // The lip waves, and turns out at its corners.
    let lip = s.powi(3) * (0.012 * (a * 4.2 + phi * 3.).sin() + 0.014 * a * a) * (1. - 0.6 * shut);
    vec((r + lip) * round.cos(), (r + lip) * round.sin(), h - 0.02 * a * a * s)
}

/// A bloom as wide as two hands, with one shape: its mouth shut.
fn bloom(seed: u64) -> Arc<AnimatedModel> {
    let maps = MaterialMaps { roughness: 0.5, ..Default::default() };
    let mut m = Supple::new(None, maps).both_sides();
    let shut = m.shape();
    let mut rng = Rng::new(seed);
    let (across, rows) = (8, 7);
    for (ring, count) in [3, 5, 5, 6, 7].into_iter().enumerate() {
        for i in 0..count {
            let phi = TAU * (i as f32 + 0.38 * ring as f32) / count as f32 + rng.range(-0.12, 0.12);
            let light = rng.unit();
            let mut last: Vec<u32> = vec![];
            for k in 0..=rows {
                let row: Vec<u32> = (0..=across)
                    .map(|j| {
                        let (a, s) = (2. * j as f32 / across as f32 - 1., k as f32 / rows as f32);
                        let spot = |a: f32, s: f32, q: f32| petal(ring, phi, a, s, q);
                        let normal = |q: f32| {
                            let e = 0.02;
                            let (da, ds) = (spot(a + e, s, q) - spot(a - e, s, q), spot(a, (s + e).min(1.), q) - spot(a, (s - e).max(0.01), q));
                            ds.cross(da).normalize_or(Z)
                        };
                        let vein = 0.10 * (a * 17. + 2. * s).sin().max(0.);
                        let deep = rgb(14, 26, 104).lerp(rgb(40, 78, 196), smoothstep(0.05, 0.75, s) * (0.75 + 0.25 * light));
                        let color = deep.lerp(rgb(140, 176, 246), smoothstep(0.72, 1., s) * 0.62 + vein * s);
                        let (p, n) = (spot(a, s, 0.), normal(0.));
                        let id = m.point(p, n, color, [a, s]);
                        m.moves(shut, id, spot(a, s, 1.) - p, normal(1.) - n);
                        id
                    })
                    .collect();
                if k > 0 {
                    for j in 0..across {
                        m.face(last[j], row[j], row[j + 1]);
                        m.face(last[j], row[j + 1], last[j + 1]);
                    }
                }
                last = row;
            }
        }
    }
    cup(&mut m, shut);
    m.finish()
}

/// The green cup under a bloom, and the five sepals bent back from it.
fn cup(m: &mut Supple, shut: usize) {
    let green = |k: f32| rgb(52, 92, 44).lerp(rgb(98, 134, 66), k);
    let mut last: Vec<u32> = vec![];
    for (z, r) in [(-0.05, 0.004), (-0.046, 0.013), (-0.028, 0.021), (-0.010, 0.019), (0.004, 0.022)] {
        let row: Vec<u32> = (0..=10)
            .map(|j| {
                let a = TAU * j as f32 / 10.;
                let out = vec(a.cos(), a.sin(), 0.);
                m.point(out * r + Z * z, (out - Z * 0.4).normalize(), green(0.4), [0., 0.])
            })
            .collect();
        for j in 0..last.len().saturating_sub(1) {
            m.face(last[j], last[j + 1], row[j + 1]);
            m.face(last[j], row[j + 1], row[j]);
        }
        last = row;
    }
    for i in 0..5 {
        let a = TAU * i as f32 / 5. + 0.3;
        let (out, side) = (vec(a.cos(), a.sin(), 0.), vec(-a.sin(), a.cos(), 0.));
        let mut last = [0; 2];
        for k in 0..=5 {
            let s = k as f32 / 5.;
            let wide = 0.014 * (1. - s).powf(0.7) + 0.0006;
            let p = |q: f32| out * (0.02 + (0.085 - 0.045 * q) * s) + Z * (-0.006 - 0.055 * s * s * (1. - 1.6 * q));
            let row = [-1., 1.].map(|w: f32| {
                let id = m.point(p(0.) + side * w * wide, (out * 0.3 - Z).normalize(), green(s), [0., 0.]);
                m.moves(shut, id, p(1.) - p(0.), Vec3::ZERO);
                id
            });
            if k > 0 {
                m.face(last[0], last[1], row[1]);
                m.face(last[0], row[1], row[0]);
            }
            last = row;
        }
    }
}

struct Rose {
    foot: Vec3,
    /// Where its head hangs when nobody is there.
    head: Vec3,
    out: Vec3,
    size: f32,
    look: Vec3,
    /// How awake it is, 0 to 1.
    wakes: f32,
    /// Seconds since it began to snap.
    snap: f32,
    /// Its next one is not before this has run out.
    rests: f32,
    aim: Vec3,
}

impl Rose {
    /// How far out its head is (0 to 1), and how far its mouth is shut.
    fn bite(t: f32) -> (f32, f32) {
        // Drawn back a little and wide open, then out like a snake, shut, home.
        let back = smoothstep(0., 0.16, t) * (1. - smoothstep(0.16, 0.24, t));
        let out = smoothstep(0.16, 0.26, t) * (1. - smoothstep(0.34, SNAP_S, t));
        let shut = smoothstep(0.235, 0.275, t) * (1. - smoothstep(0.5, 1.2, t));
        (out - 0.3 * back, shut - 0.32 * back)
    }

    /// Lets time pass for it; the place it looks at, if somebody is there.
    /// True when it snaps now.
    fn live(&mut self, dt: f32, face: Option<Vec3>, clock: f32, k: usize) -> bool {
        self.snap += dt;
        self.rests = (self.rests - dt).max(0.);
        let head = self.head;
        let near = face.map_or(f32::MAX, |p| p.distance(head));
        let goes = near < SNAPS_M && self.rests == 0. && self.wakes > 0.75;
        if goes {
            self.snap = 0.;
            self.rests = LOOKS_AWAY_S + 1.5 + 2.5 * dice(k as i64, (clock * 7.) as u64 & 1023);
            self.aim = (face.unwrap_or(head) - head).normalize_or(self.out);
        }
        let innocent = self.snap > 0.45 && self.snap < LOOKS_AWAY_S;
        let wants = if near < SEES_M { 1. } else { 0. };
        self.wakes += (wants - self.wakes) * (1. - (-dt * 2.4).exp());
        // By itself it nods about; the clock sees to that for everyone alike.
        let sway = clock * 0.5 + k as f32 * 1.3;
        let idle = (self.out + Y * 0.55 + vec(sway.sin(), 0.4 * (sway * 0.7).sin(), (sway * 0.8).cos()) * 0.22).normalize();
        let goal = match face {
            Some(p) if self.snap <= 0.45 && self.snap > 0. => (p - head).normalize_or(idle).lerp(self.aim, 0.5),
            // Up and away over the shoulder: who, me?
            Some(p) if innocent => (Y * 1.1 + (p - head).cross(Y).normalize_or(X) * if k.is_multiple_of(2) { 0.9 } else { -0.9 }).normalize(),
            Some(p) => idle.lerp((p - head).normalize_or(idle), ease(self.wakes)),
            None => idle,
        };
        let quick = if innocent { 5. } else { 6.5 };
        self.look = self.look.lerp(goal, 1. - (-dt * quick).exp()).normalize_or(self.out);
        goes
    }

    /// The stem now, and how far the mouth is shut.
    fn pose(&self, clock: f32, k: usize) -> (Hang, f32) {
        let (out, shut) = Self::bite(self.snap);
        let sway = clock * 0.6 + k as f32 * 2.1;
        let drift = vec(sway.sin(), 0., (sway * 0.83).cos()) * 0.02;
        // Awake it leans over to have a closer look.
        let near = self.look.with_y(0.) * 0.09 * self.wakes;
        let head = self.head + drift + near + self.aim * (LUNGE_M * out);
        let rise = (self.head.y - self.foot.y) * 0.45;
        let up = (Y + self.out * 0.25) * rise;
        ([self.foot, self.foot + up, head - self.look * 0.28 - Y * 0.12, head], shut)
    }
}

pub(super) struct Roses {
    cast: Cast,
    stems: Puppets,
    heads: Puppets,
    roses: Vec<Rose>,
    posts: Vec<Solid>,
    solid: Option<SolidsId>,
}

impl Roses {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let middle = house.origin + house.decks["roses"].center;
        let (stem, blooms) = (stem(), [bloom(1), bloom(2)]);
        let pot = prop("planter")?;
        let (mut cast, mut stems, mut heads) = (Cast::default(), Puppets::default(), Puppets::default());
        let (mut roses, mut posts) = (vec![], vec![]);
        let mut rng = Rng::new(0xb1e);
        for (x, z, turn) in BEDS {
            let foot = middle + vec(x, 0., z);
            cast.add(pot.clone(), at(foot).with_yaw_deg(turn));
            posts.push(Solid::post(foot, 0.7, 0.9));
            for i in 0..EACH {
                let out = Quat::from_rotation_y(TAU * (i as f32 + rng.range(-0.2, 0.2)) / EACH as f32) * X;
                let root = foot + out * 0.2 + Y * 0.76;
                let tall = [0.72, 0.98, 0.62, 0.86, 0.5][i] + rng.range(0., 0.1);
                let rose = Rose {
                    foot: root,
                    head: root + out * rng.range(0.22, 0.4) + Y * tall,
                    out,
                    size: rng.range(0.92, 1.2),
                    look: out,
                    wakes: 0.,
                    snap: 60.,
                    rests: 0.,
                    aim: out,
                };
                stems.add(&stem, at(root));
                heads.add(&blooms[i % 2], at(rose.head).with_scale(rose.size));
                roses.push(rose);
            }
        }
        Ok(Self { cast, stems, heads, roses, posts, solid: None })
    }
}

impl Part for Roses {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        let there = self.cast.enter(world, 2)? && self.stems.enter(world, 3)? && self.heads.enter(world, 3)?;
        if there {
            self.solid = Some(world.add_solids(std::mem::take(&mut self.posts))?);
        }
        Ok(there)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        let clock = see.now.seconds.rem_euclid(3600.) as f32;
        let face = see.who.feet.map(|feet| feet + Y * 1.45);
        let mut busy = self.roses.iter().any(|r| r.snap < 0.35);
        let mut weights = [0.; 9];
        for (k, rose) in self.roses.iter_mut().enumerate() {
            // One after another: a hedge that snaps all at once is a machine.
            if busy && rose.rests < 0.2 {
                rose.rests = 0.2 + 0.3 * (k % 3) as f32;
            }
            if rose.live(see.dt, face, clock, k) {
                busy = true;
                see.heard.push(("palace_rose_snap", rose.head));
            }
            let (hang, shut) = rose.pose(clock, k);
            lean(&stem_rest(), &hang.map(|p| p - rose.foot), &mut weights);
            self.stems.lean(world, k, &weights)?;
            let turn = Quat::from_rotation_arc(Z, (hang[3] - hang[2]).normalize_or(Y));
            self.heads.put(world, k, at(hang[3] + turn * Z * 0.045 * rose.size).with_rotation(turn).with_scale(rose.size))?;
            self.heads.lean(world, k, &[shut])?;
        }
        Ok(())
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        Some(self.cast.all().chain(self.stems.all()).chain(self.heads.all()).collect())
    }

    fn leave(&mut self, world: &mut World) {
        if let Some(id) = self.solid.take() {
            world.remove_solids(id);
        }
        self.heads.leave(world);
        self.stems.leave(world);
        self.cast.leave(world);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rose_snaps_a_hands_breadth_and_then_looks_away() {
        let mut rose = Rose { foot: Vec3::ZERO, head: Y, out: X, size: 1., look: X, wakes: 0., snap: 60., rests: 0., aim: X };
        let face = vec(1.2, 1.3, 0.);
        let (mut snaps, mut reach, mut away) = (0, 0f32, f32::MAX);
        for i in 0..60 * 12 {
            let clock = i as f32 / 60.;
            snaps += usize::from(rose.live(1. / 60., Some(face), clock, 0));
            let (hang, shut) = rose.pose(clock, 0);
            reach = reach.max(hang[3].x);
            assert!((-0.4..=1.01).contains(&shut));
            if (1.4..2.4).contains(&rose.snap) {
                away = away.min(rose.look.dot((face - rose.head).normalize()));
            }
        }
        assert!((2..5).contains(&snaps), "{snaps} snaps in twelve seconds");
        assert!((0.2..0.45).contains(&reach), "it reached {reach} m");
        assert!(away < 0.5, "it still stares: {away}");
    }
}
