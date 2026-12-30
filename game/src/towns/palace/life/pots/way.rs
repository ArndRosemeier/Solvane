//! Where the wandering pots stand and how they get from place to place, all
//! by the world's clock: every beat a pot goes to the stand the sun (or the
//! moon) looks at now, so that the seven of them are a slow sundial.
use super::*;
use solvane_rules::world::WorldFile;

pub const POTS: usize = 7;
pub const LEGS: usize = 7;
/// Walks a day; the pots take their turns one after another.
const BEATS: usize = 40;
const SPEED: f32 = 0.46;
/// One round of steps (s), and the share of it a foot is in the air.
const ROUND: f32 = 1.45;
const SWING: f32 = 0.3;
const START: f32 = 0.9;
/// When (s) in its beat a pot pushes out its roots, gets up, and goes.
const ROOTS: f32 = 1.3;
const UP: f32 = 3.1;
const GO: f32 = 4.5;
const DOWN: f32 = 1.3;
const IN: f32 = 2.3;
/// How high it carries itself, and how far out its feet stand (m).
pub const RISE: f32 = 0.27;
pub const REACH: f32 = 0.74;

/// The way root `i` goes from the pot.
pub fn ray(i: usize) -> Vec3 {
    let a = TAU * (i as f32 + 0.2 * (i % 2) as f32) / LEGS as f32;
    vec(a.cos(), 0., a.sin())
}

struct Stand {
    at: Vec3,
    /// The point of the round it steps out to.
    node: usize,
    /// A pot goes by turns to a stand of one kind and of the other.
    kind: usize,
}

/// The places of one or two pots and the way round between them.
struct Haunt {
    nodes: Vec<Vec3>,
    /// The way closes; a bridge has two ends.
    round: bool,
    stands: Vec<Stand>,
    /// The spot the sun draws them to lies this far (m) from the middle.
    middle: Vec3,
    wide: Vec3,
}

impl Haunt {
    /// Before the round of still planters, and in the gaps they leave.
    /// `half` 0 is the side of the doors, 1 the other: one pot each, so that
    /// none has to pass where another stands.
    fn garden(c: Vec3, half: usize) -> Self {
        let turn = |i: usize| TAU * (13 * half + i) as f32 / 26.;
        let ray = |i: usize, r: f32| c + vec(turn(i).sin() * r, 0., turn(i).cos() * r);
        // Inside of the giants' fork, outside of the florist.
        let nodes: Vec<_> = (0..13).map(|i| ray(i, if half == 1 && i > 6 { 8. } else { 8.6 })).collect();
        // Where a pot gets through between two of them (`glass/rooms.rs`, `conservatory`).
        let gaps: &[usize] = [&[3, 9][..], &[4, 6, 7, 10]][half];
        let mut stands: Vec<_> = gaps.iter().map(|&node| Stand { at: ray(node, 12.4), node, kind: 0 }).collect();
        for node in 1..12 {
            let at = ray(node, 7.6);
            let q = at - c;
            // Off both doors, the giants' fork, the gardener and the florist.
            let free = (q.z.abs() > 4. || q.x < 0.) && (q.x.abs() > 4. || q.z < 0.);
            let taken = [vec(-7., 0., 6.), vec(3., 0., 6.), vec(-6., 0., -4.)];
            if free && taken.iter().all(|t| q.distance(*t) > 1.6) {
                stands.push(Stand { at, node, kind: 1 });
            }
        }
        Self { nodes, round: false, stands, middle: c, wide: vec(11., 0., 11.) }
    }

    /// Eight places between four doors, in the corners of the hall. The way
    /// from one to the next goes in front of the table in each corner.
    fn rotunda(c: Vec3) -> Self {
        let (mut nodes, mut stands) = (vec![], vec![]);
        for i in 0..8 {
            let q = Quat::from_rotation_y(TAU * (i / 2) as f32 / 4.);
            let (near, far) = [(vec(6., 0., 12.4), vec(7.6, 0., 14.4)), (vec(12.4, 0., 6.), vec(14.4, 0., 7.6))][i % 2];
            if i % 2 == 1 {
                nodes.push(c + q * vec(6.9, 0., 6.9));
            }
            let node = nodes.len();
            nodes.push(c + q * near);
            for (kind, p) in [far, near].into_iter().enumerate() {
                stands.push(Stand { at: c + q * p, node, kind });
            }
        }
        Self { nodes, round: true, stands, middle: c, wide: vec(13., 0., 13.) }
    }

    /// The corners of a small terrace, but for the one a person stands in.
    fn terrace(c: Vec3, out: f32, taken: Option<Vec3>) -> Self {
        let corners = [vec(1., 0., 1.), vec(1., 0., -1.), vec(-1., 0., -1.), vec(-1., 0., 1.)];
        let nodes = corners.map(|k| c + k * 2.).to_vec();
        let stands = corners
            .into_iter()
            .enumerate()
            .filter(|(_, k)| taken.is_none_or(|t| (*k * out).distance(t) > 2.))
            .map(|(node, k)| Stand { at: c + k * out, node, kind: node % 2 })
            .collect();
        Self { nodes, round: true, stands, middle: c, wide: vec(out, 0., out) }
    }

    /// Along the rails of a level bridge, one side and the other by turns.
    fn bridge(f: &Flight) -> Self {
        let side = f.dir.cross(Y);
        let n = (f.run / 5.) as usize;
        let nodes: Vec<_> = (1..n).map(|i| f.start + f.dir * f.run * i as f32 / n as f32).collect();
        let stands = nodes
            .iter()
            .enumerate()
            .map(|(node, p)| Stand { at: *p + side * [1.75, -1.75][node % 2], node, kind: node % 2 })
            .collect();
        let middle = (f.start + f.end) * 0.5;
        Self { nodes, round: false, stands, middle, wide: f.dir.abs() * f.run * 0.5 }
    }

    fn sunny(&self, sun: Vec3, kind: usize) -> usize {
        let spot = self.middle + sun.with_y(0.).normalize() * self.wide;
        (0..self.stands.len())
            .filter(|&i| self.stands[i].kind == kind)
            .min_by(|&a, &b| self.stands[a].at.distance(spot).total_cmp(&self.stands[b].at.distance(spot)))
            .expect("every haunt has stands of both kinds")
    }

    fn path(&self, from: usize, to: usize) -> Vec<Vec3> {
        let (a, b) = (&self.stands[from], &self.stands[to]);
        let n = self.nodes.len();
        let mut out = vec![a.at];
        let ahead = (b.node + n - a.node) % n;
        let forward = if self.round { ahead <= n - ahead } else { b.node >= a.node };
        let mut k = a.node;
        out.push(self.nodes[k]);
        while k != b.node {
            k = if forward { (k + 1) % n } else { (k + n - 1) % n };
            out.push(self.nodes[k]);
        }
        out.push(b.at);
        out.dedup_by(|a, b| a.distance(*b) < 0.01);
        out
    }
}

/// One walk from stand to stand.
#[derive(Clone, Default)]
pub struct Walk {
    path: Vec<Vec3>,
    long: f32,
}

impl Walk {
    fn new(path: Vec<Vec3>) -> Self {
        let long = path.windows(2).map(|w| w[0].distance(w[1])).sum();
        Self { path, long }
    }

    fn at(&self, mut far: f32) -> Vec3 {
        for w in self.path.windows(2) {
            let step = w[0].distance(w[1]);
            if far <= step {
                return w[0].lerp(w[1], far / step);
            }
            far -= step;
        }
        self.path[self.path.len() - 1]
    }

    /// How long it is on its way (s), its feet brought together included.
    fn march(&self) -> f32 {
        if self.long < 0.1 {
            0.
        } else {
            self.long / SPEED + START + 1.4 * ROUND
        }
    }

    /// How far the pot has come `t` seconds after it set out.
    fn come(&self, t: f32) -> f32 {
        let end = self.long / SPEED + START;
        let t = t.clamp(0., end);
        let ramp = |t: f32| if t < START { t * t / (2. * START) } else { t - START * 0.5 };
        let far = if t < end * 0.5 { ramp(t) } else { end - START - ramp(end - t) };
        (far * SPEED).clamp(0., self.long)
    }

    /// Where foot `i` is on the way, how high, and whether it carries.
    /// It stands on one spot until its next step.
    fn foot(&self, i: usize, t: f32) -> (f32, f32) {
        let late = ((i * 3) % LEGS) as f32 / LEGS as f32;
        let turn = t / ROUND - late;
        let k = turn.floor();
        if k < 0. {
            return (0., 0.);
        }
        // It lands where the pot will be half way through its next stand.
        let lands = |k: f32| self.come((k + late + SWING + (1. - SWING) * 0.5) * ROUND);
        let from = if k == 0. { 0. } else { lands(k - 1.) };
        let to = lands(k);
        let u = ((turn - k) / SWING).min(1.);
        let high = if u < 1. { (to - from).min(0.3) / 0.3 * (u * std::f32::consts::PI).sin() } else { 0. };
        (from + (to - from) * ease(u), high * 0.15)
    }

    /// The whole of it, until the roots are in again (s).
    pub fn lasts(&self) -> f32 {
        GO + self.march() + DOWN + IN
    }
}

/// How a pot is `t` seconds into its beat.
#[derive(Clone, Copy, Debug)]
pub struct Act {
    /// Its foot, the floor's height taken off.
    pub at: Vec3,
    pub rise: f32,
    /// Leaning (degrees): forward and sideways of its way; its turn.
    pub sway: Vec3,
    pub ahead: Vec3,
    /// Where each root touches the floor, and how far it has grown.
    pub feet: [(Vec3, f32); LEGS],
    /// It stands like any other pot: nobody saw anything.
    pub still: bool,
}

impl Walk {
    /// What one hears, and when (s): earth that gives way, the foot of the
    /// pot leaving the floor and coming down on it.
    pub fn sounds(&self) -> [(&'static str, f32); 3] {
        let sit = GO + self.march() + DOWN;
        [("palace_pot_earth", ROOTS), ("palace_pot_scrape", UP + 0.1), ("palace_pot_scrape", sit - 0.1)]
    }

    pub fn act(&self, t: f32) -> Act {
        let march = self.march();
        let (sit, end) = (GO + march, self.lasts());
        let still = t >= end;
        let up = smoothstep(UP, GO - 0.1, t) * (1. - smoothstep(sit, sit + DOWN, t));
        let go = (t - GO).clamp(0., march);
        let far = self.come(go);
        let at = self.at(far);
        let next = self.at((far + 0.3).min(self.long)) - self.at((far - 0.3).max(0.));
        let ahead = next.with_y(0.).normalize_or(Z);
        // Once it is up it lurches with every other step.
        let beat = TAU * go / ROUND;
        let pace = smoothstep(0., 1., go) * (1. - smoothstep(march - 1.6, march - 0.4, go)) * up;
        let shiver = smoothstep(0., 0.25, t) * (1. - smoothstep(ROOTS, ROOTS + 0.5, t))
            + 0.4 * smoothstep(sit + DOWN - 0.1, sit + DOWN, t) * (1. - smoothstep(sit + DOWN + 0.2, sit + DOWN + 0.7, t));
        let push = smoothstep(UP - 0.3, UP + 0.4, t) * (1. - smoothstep(UP + 0.4, GO + 0.3, t));
        let feet = std::array::from_fn(|i| {
            let out = ray(i);
            let (d, high) = self.foot(i, go);
            let late = 0.14 * ((i * 4) % LEGS) as f32;
            let grown = smoothstep(ROOTS + late, UP + 0.2 + late * 0.5, t)
                * (1. - smoothstep(sit + DOWN * 0.7 + late, end - 0.9 + late, t));
            (self.at(d) + out * REACH + Y * high, grown)
        });
        Act {
            at,
            rise: up * (RISE + 0.022 * (2. * beat).sin() * pace),
            sway: vec(
                pace * (3.2 + 2.2 * (2. * beat + 0.7).sin()) - 5. * push,
                2.2 * shiver * (t * 37.).sin() + pace * 3.5 * (beat + 1.).cos(),
                1.1 * shiver * (t * 29.).cos() + pace * 5.2 * beat.sin(),
            ),
            ahead,
            feet,
            still,
        }
    }
}

/// Every walk of a day of all the pots that go about.
pub struct Rounds {
    haunts: Vec<Haunt>,
    /// By pot: its haunt and, by beat, the stand it goes to.
    pots: Vec<(usize, Vec<usize>)>,
    pub day_s: f64,
    pub beat_s: f64,
}

impl Rounds {
    pub fn plan(house: &Palace, clock: &WorldFile) -> Self {
        let deck = |k: &str| house.decks[k].center;
        let level = |a: &str, b: &str| {
            let (a, b) = (deck(a), deck(b));
            let mid = (a + b) * 0.5;
            (house.walks.iter())
                .min_by(|f, g| {
                    let off = |f: &Flight| ((f.start + f.end) * 0.5).distance(mid);
                    off(f).total_cmp(&off(g))
                })
                .expect("the palace has bridges")
        };
        let haunts = vec![
            Haunt::garden(deck("garden"), 0),
            Haunt::rotunda(deck("rotunda")),
            Haunt::terrace(deck("hedge"), 3.65, None),
            // The porter stands in the fourth corner.
            Haunt::terrace(deck("landing"), 4.5, Some(vec(3., 0., -3.))),
            Haunt::bridge(level("garden", "rotunda")),
            Haunt::garden(deck("garden"), 1),
        ];
        let day_s = clock.clock.day_s;
        let beat_s = day_s / BEATS as f64;
        // Haunt, and how far (degrees) beside the sun this pot likes it.
        let homes = [(0, 34.), (5, -42.), (1, 50.), (1, -65.), (2, 0.), (3, 0.), (4, 0.)];
        let pots = homes
            .into_iter()
            .enumerate()
            .map(|(k, (h, beside))| {
                let stand = |beat: usize| {
                    let s = (beat as f64 + 0.3 - k as f64 / POTS as f64) * beat_s;
                    let sun = PhysicalSky::at_hour(clock.hour_of(s) as f32).sun();
                    let haunt: &Haunt = &haunts[h];
                    haunt.sunny(Quat::from_rotation_y(f32::to_radians(beside)) * sun, (beat + k) % 2)
                };
                (h, (0..BEATS).map(stand).collect())
            })
            .collect();
        Self { haunts, pots, day_s, beat_s }
    }

    /// Which beat pot `k` is in and how far (s) into it.
    pub fn beat(&self, k: usize, seconds: f64) -> (i64, f32) {
        let t = seconds + self.beat_s * k as f64 / POTS as f64;
        (t.div_euclid(self.beat_s) as i64, t.rem_euclid(self.beat_s) as f32)
    }

    /// The walk pot `k` begins its beat with.
    pub fn walk(&self, k: usize, beat: i64) -> Walk {
        let (h, stands) = &self.pots[k];
        let at = |b: i64| stands[b.rem_euclid(BEATS as i64) as usize];
        Walk::new(self.haunts[*h].path(at(beat - 1), at(beat)))
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub fn walk() -> Walk {
        Walk::new(vec![Vec3::ZERO, X * 2., vec(2., 0., 3.), vec(6., 0., 3.)])
    }

    #[test]
    fn a_root_that_carries_never_slides() {
        let w = walk();
        let mut carried = 0;
        let mut last = w.act(0.).feet;
        for i in 1..(w.lasts() * 60.) as usize {
            let act = w.act(i as f32 / 60.);
            for (foot, before) in act.feet.iter().zip(&last) {
                if foot.0.y == 0. && before.0.y == 0. {
                    carried += 1;
                    assert!(foot.0.distance(before.0) < 1e-3, "a foot slides at {i}");
                }
                assert!(foot.0.distance(before.0) < 0.1, "a foot jumps at {i}");
                assert!((foot.0 - act.at).with_y(0.).length() < REACH + 0.42, "a root is torn off at {i}");
            }
            // Most of the roots stand at any time.
            assert!(act.feet.iter().filter(|f| f.0.y > 0.).count() <= 3);
            last = act.feet;
        }
        assert!(carried > 4000);
        let end = w.act(w.lasts());
        assert!(end.still && end.at.distance(vec(6., 0., 3.)) < 1e-3 && end.rise == 0.);
        assert!(end.feet.iter().all(|f| f.1 == 0.), "the roots are in again");
    }
}
