//! Books that take off from their shelf, fly round the lamp with their covers
//! for wings and slide home into another place. Sometimes it is the wrong
//! one: out again, two places on. Whoever walks by may be followed for a few
//! steps, until the book remembers itself.
use super::*;
use engine::glam::Mat3;

/// A folio: how far its boards reach from the spine, how high it stands and
/// how thick half of it is (m).
const WIDE: f32 = 0.40;
const HIGH: f32 = 0.54;
const THICK: f32 = 0.06;
/// Between the boards of a case there is room for one of this size.
const SIZE: f32 = 0.76;
/// How deep it goes into the shelf, and from one place there to the next (m).
const DEEP: f32 = WIDE * SIZE;
const PLACE_M: f32 = 0.36;
const BOARD: f32 = 0.011;
/// One flight in every beat (s), and how long it takes.
const BEAT_S: f64 = 31.;
const OUT_S: f32 = 1.1;
const FLY_S: f32 = 15.;
const ERR_S: f32 = 4.4;
/// Seconds a book goes along with somebody, and until it may again.
const ALONG_S: f32 = 5.5;
const FORGETS_S: f32 = 28.;

/// A place in a shelf: where the spine of the book stands, and the way in.
#[derive(Clone, Copy)]
struct Slot {
    spine: Vec3,
    into: Vec3,
}

/// Where a book is, how it is turned, and how far its covers stand up
/// (degrees over level; 90 is shut).
#[derive(Clone, Copy)]
struct Pose {
    p: Vec3,
    q: Quat,
    open: f32,
    seen: bool,
}

#[derive(Default)]
struct Friend {
    /// Seconds it has gone along with the player; none while it does not.
    along: Option<f32>,
    rests: f32,
    /// How much of its way is theirs.
    share: f32,
    p: Vec3,
}

pub(super) struct Books {
    cast: Cast,
    origin: Vec3,
    /// The middle of the hall, how far out and how high they fly.
    hall: Vec3,
    round: f32,
    high: f32,
    slots: Vec<Slot>,
    friends: Vec<Friend>,
    feet: Option<Vec3>,
    seed: u64,
    heard: Vec<i64>,
}

fn leathers() -> [Color; 5] {
    [rgb(126, 30, 38), rgb(28, 62, 112), rgb(30, 88, 62), rgb(150, 98, 48), rgb(92, 46, 104)]
}

/// A patch of a page; `side` says which way round it looks up.
fn quad(m: &mut Mesh, side: f32, c: [Vec3; 4], color: Color) -> EngineResult<()> {
    let ids: Vec<_> = c.into_iter().map(|p| m.add_point(p)).collect::<EngineResult<_>>()?;
    for id in &ids {
        m.set_point_color(*id, color)?;
    }
    if side > 0. {
        m.add_quad(ids[0], ids[1], ids[2], ids[3])
    } else {
        m.add_quad(ids[3], ids[2], ids[1], ids[0])
    }
}

/// Half a book: its board below, a swell of pages on it, print on the pages.
/// `side` 1 opens to +X from the spine, -1 to -X.
fn half(side: f32, leather: Color, rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let gilt = rgb(214, 168, 88);
    let board = BOARD;
    m.add_box(vec(side * WIDE * 0.5, board * 0.5, 0.), vec(WIDE, board, HIGH), leather)?;
    // Gilt on the outside of the board: a frame and a lozenge.
    let below = -0.0015;
    for z in [-1., 1.] {
        m.add_box(vec(side * WIDE * 0.53, below, z * HIGH * 0.42), vec(WIDE * 0.78, 0.004, 0.008), gilt)?;
        m.add_box(vec(side * WIDE * (0.53 + 0.36 * z), below, 0.), vec(0.008, 0.004, HIGH * 0.80), gilt)?;
    }
    m.add_box(vec(side * WIDE * 0.53, below, 0.), vec(0.075, 0.004, 0.13), gilt)?;
    m.add_box(vec(side * WIDE * 0.53, below - 0.003, 0.), vec(0.045, 0.003, 0.09), leather)?;
    for z in [-0.15, -0.05, 0.05, 0.15] {
        m.add_box(vec(side * 0.012, below, z), vec(0.03, 0.007, 0.012), gilt)?;
    }
    // The pages swell from the spine and run down to the fore edge.
    let (long, high) = (WIDE - 0.022, HIGH * 0.5 - 0.016);
    let swell = |u: f32| board + THICK * (0.36 + 0.64 * (u * PI).sin().max(0.).powf(0.6)) * (1. - 0.45 * u);
    let steps = 9;
    let paper = |k: f32| rgb(240, 228, 200).lerp(rgb(206, 186, 146), k);
    for i in 0..steps {
        let (a, b) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
        let point = |u: f32, y: f32, z: f32| vec(side * u * long, y, z);
        quad(&mut m, side, [point(a, swell(a), high), point(b, swell(b), high), point(b, swell(b), -high), point(a, swell(a), -high)], paper(0.35 * (1. - b).powi(4)))?;
        // Head and tail, a sheaf of edges.
        for k in 0..5 {
            let y = |u: f32, k: usize| board + (swell(u) - board) * k as f32 / 5.;
            let edge = paper([0.2, 0.9, 0.35, 1., 0.5][(k + i) % 5]);
            quad(&mut m, side, [point(a, y(a, k), high), point(b, y(b, k), high), point(b, y(b, k + 1), high), point(a, y(a, k + 1), high)], edge)?;
            quad(&mut m, side, [point(b, y(b, k), -high), point(a, y(a, k), -high), point(a, y(a, k + 1), -high), point(b, y(b, k + 1), -high)], edge)?;
        }
    }
    let fore = side * long;
    for k in 0..5 {
        let y = |k: usize| board + (swell(1.) - board) * k as f32 / 5.;
        quad(&mut m, side, [vec(fore, y(k), high), vec(fore, y(k), -high), vec(fore, y(k + 1), -high), vec(fore, y(k + 1), high)], paper(0.2 + 0.18 * k as f32))?;
    }
    // Print: lines that follow the swell, a red initial, now and then a plate.
    let line = |m: &mut Mesh, u: [f32; 2], z: f32, thick: f32, ink: Color| -> EngineResult<()> {
        let parts = 5;
        for i in 0..parts {
            let t = |i: usize| u[0] + (u[1] - u[0]) * i as f32 / parts as f32;
            let (a, b) = (t(i), t(i + 1));
            // Over the page by more than its facets sag.
            let p = |u: f32, z: f32| vec(side * u * long, swell(u) + 0.0016, z);
            quad(m, side, [p(a, z + thick), p(b, z + thick), p(b, z), p(a, z)], ink)?;
        }
        Ok(())
    };
    let ink = rgb(62, 48, 44);
    let plate = rng.chance(0.4);
    for row in 0..13 {
        let z = -high + 0.038 + row as f32 * 0.0275;
        if plate && row < 6 {
            continue;
        }
        let end = if row % 5 == 4 { rng.range(0.4, 0.7) } else { rng.range(0.84, 0.88) };
        line(&mut m, [if row == 0 { 0.3 } else { 0.16 }, end], z, 0.009, ink)?;
    }
    if plate {
        line(&mut m, [0.2, 0.86], -high + 0.036, 0.145, rgb(74, 118, 132))?;
    } else {
        line(&mut m, [0.16, 0.27], -high + 0.026, 0.03, rgb(158, 40, 34))?;
    }
    m.set_surface_material(SurfaceMaterial { roughness: 0.62, ..Default::default() });
    Ok(m)
}

/// The back of the binding, one metre to each side: it is drawn as narrow as
/// the book is thick. Rounded, with raised bands and a title in gilt.
fn back(leather: Color) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let gilt = rgb(214, 168, 88);
    let bulge = |u: f32| -0.022 * (1. - u * u).max(0.).sqrt() - 0.001;
    let mut strip = |z: [f32; 2], out: f32, color: Color| -> EngineResult<()> {
        let n = 6;
        for i in 0..n {
            let u = |i: usize| -1. + 2. * i as f32 / n as f32;
            let (a, b) = (u(i), u(i + 1));
            let c = [vec(a, bulge(a) - out, z[0]), vec(b, bulge(b) - out, z[0]), vec(b, bulge(b) - out, z[1]), vec(a, bulge(a) - out, z[1])];
            let ids: Vec<_> = c.into_iter().map(|p| m.add_point(p)).collect::<EngineResult<_>>()?;
            for id in &ids {
                m.set_point_color(*id, color)?;
            }
            m.add_quad(ids[0], ids[1], ids[2], ids[3])?;
        }
        Ok(())
    };
    strip([-HIGH * 0.5, HIGH * 0.5], 0., leather)?;
    for z in [-0.17, -0.08, 0.05, 0.14] {
        strip([z, z + 0.014], 0.006, leather)?;
        strip([z + 0.018, z + 0.021], 0.0015, gilt)?;
    }
    strip([-0.048, 0.03], 0.0015, gilt)?;
    strip([-0.04, 0.022], 0.003, leather.lerp(rgb(20, 14, 16), 0.5))?;
    m.set_surface_material(SurfaceMaterial { roughness: 0.6, ..Default::default() });
    Ok(m)
}

impl Books {
    pub fn prepare(house: &Palace, room: &str, many: usize) -> EngineResult<Self> {
        let deck = &house.decks[room];
        let mut slots = vec![];
        // The cases along both sides (`glass/rooms.rs`, `bookcase`), their upper boards.
        for side in [-1., 1.] {
            for sign in [-1., 1.] {
                for row in 4..8 {
                    for j in 1..15 {
                        slots.push(Slot {
                            spine: deck.center
                                + vec(
                                    side * (deck.half.x - 1.56),
                                    0.192 + 0.49 * row as f32 + HIGH * SIZE * 0.5,
                                    sign * 6.96 + (j as f32 - 7.5) * PLACE_M,
                                ),
                            into: X * side,
                        });
                    }
                }
            }
        }
        let mut cast = Cast::default();
        let mut rng = Rng::new(many as u64);
        let hidden = at(house.origin - Y * 150.);
        for k in 0..many {
            let leather = leathers()[k % 5];
            for side in [1., -1.] {
                cast.add(half(side, leather, &mut rng)?.prepare(), hidden);
            }
            cast.add(back(leather)?.prepare(), hidden);
        }
        // Where something is fought they keep to the walls, over all heads.
        let fought = room == "index";
        Ok(Self {
            cast,
            origin: house.origin,
            hall: deck.center,
            round: if fought { 13.5 } else { 5.6 },
            high: if fought { 5.6 } else { 2.75 },
            slots,
            friends: (0..many).map(|_| Friend::default()).collect(),
            feet: None,
            seed: many as u64,
            heard: vec![i64::MIN; many],
        })
    }

    /// The slot book `k` stands in when beat `n` begins, and whether it goes
    /// for the wrong one first.
    fn home(&self, k: usize, n: i64) -> usize {
        let share = self.slots.len() / self.friends.len();
        // Each has shelves of its own, so no two ever want one slot; from beat
        // to beat it changes over to the other side of the hall.
        let r = dice(n, self.seed * 64 + k as u64);
        let own = k + self.friends.len() * ((r * share as f32) as usize).min(share - 1);
        let other = (own + if n.rem_euclid(2) == 0 { 0 } else { self.slots.len() / 2 }) % self.slots.len();
        other - other % 14 + (other % 14).clamp(1, 11)
    }

    fn beat(&self, k: usize, seconds: f64) -> (i64, f32) {
        // Two and two they set out close after each other.
        let pairs = self.friends.len().div_ceil(2);
        let late = BEAT_S * (k / 2) as f64 / pairs as f64 + (k % 2) as f64 * 1.7;
        let t = seconds + late;
        (t.div_euclid(BEAT_S) as i64, t.rem_euclid(BEAT_S) as f32)
    }

    fn errs(&self, k: usize, n: i64) -> bool {
        dice(n, 900 + self.seed * 64 + k as u64) < 0.4
    }

    /// The way round the lamp from slot to slot, 0 to 1.
    fn way(&self, k: usize, n: i64, from: Slot, to: Slot, u: f32) -> Vec3 {
        let gate = |s: Slot| s.spine - s.into * 0.75;
        let (a, b) = (gate(from), gate(to));
        let r = |i: u64| dice(n, 77 + 8 * k as u64 + i) - 0.5;
        let spin = if r(0) > 0. { 1. } else { -1. };
        let out = |p: Vec3| (p - self.hall).with_y(0.).normalize();
        // Round the lamp from the one to the other, always the same way
        // about, and once more round if that is too short to be a flight.
        let turn = (out(a).cross(out(b)).y * spin).atan2(out(a).dot(out(b))).rem_euclid(TAU);
        let turn = if turn < 2.4 { turn + TAU } else { turn };
        let ring = |share: f32, y: f32| {
            let by = 0.35 + (turn - 0.65) * share;
            self.hall + Quat::from_rotation_y(by * spin) * out(a) * self.round + Y * (self.high + y)
        };
        let points = [
            a + from.into * 0.6,
            a,
            ring(0., 0.5 + r(1)),
            ring(0.25, 0.9 + r(2)),
            ring(0.5, 0.7 + 1.2 * r(3)),
            ring(0.75, 0.6 + r(4)),
            ring(1., 0.5 + 0.6 * r(5)),
            b,
            b + to.into * 0.6,
        ];
        // Uniform Catmull-Rom through all but the ends, which give the
        // direction it leaves and comes in with.
        let legs = (points.len() - 3) as f32;
        let i = ((u * legs) as usize).min(points.len() - 4);
        let t = (u * legs - i as f32).clamp(0., 1.);
        let [p, q, r, s] = [points[i], points[i + 1], points[i + 2], points[i + 3]];
        q + ((r - p) * t + (p * 2. - q * 5. + r * 4. - s) * t * t + (q * 3. - p - r * 3. + s) * t * t * t) * 0.5
    }

    /// Shut and upright in the shelf, `out` in front of its place.
    fn shelved(slot: Slot, out: f32) -> Pose {
        let q = Quat::from_mat3(&Mat3::from_cols(slot.into.cross(-Y), slot.into, -Y));
        Pose { p: slot.spine - slot.into * out, q, open: 90., seen: out > 0.02 - DEEP }
    }

    /// On the wing at `p`, its head the way it flies.
    fn flying(p: Vec3, pace: Vec3, turn: f32, t: f32, k: usize) -> Pose {
        let ahead = pace.normalize_or(Z);
        let flat = Vec3::new(ahead.x, ahead.y * 0.5, ahead.z).normalize_or(Z);
        let side = Y.cross(flat).normalize_or(X);
        let up = flat.cross(side);
        let q = Quat::from_mat3(&Mat3::from_cols(side, up, flat));
        // It beats hard while it climbs and sails with its covers a little up.
        let work = smoothstep(-0.25, 0.35, ahead.y) * 0.75 + 0.25;
        let beat = TAU * (2.1 * t + 0.37 * k as f32);
        let gust = smoothstep(0.2, 0.8, (t * 0.7 + k as f32 * 1.9).sin());
        let effort = work.max(gust);
        Pose {
            p: p - Y * 0.07 * effort * beat.sin(),
            q: q * Quat::from_rotation_z(turn.clamp(-0.6, 0.6)),
            open: 14. + effort * 38. * beat.sin(),
            seen: true,
        }
    }

    /// Book `k`, `t` seconds into its beat `n`.
    fn pose(&self, k: usize, n: i64, t: f32) -> Pose {
        let (from, to) = (self.slots[self.home(k, n - 1)], self.slots[self.home(k, n)]);
        let errs = self.errs(k, n);
        // The wrong place is two along; there it goes in half way.
        let wrong = Slot { spine: to.spine + Z * PLACE_M * 3., ..to };
        let aim = if errs { wrong } else { to };
        let fly = |t: f32| self.way(k, n, from, aim, ease((t / FLY_S).clamp(0., 1.)) * 0.35 + (t / FLY_S).clamp(0., 1.) * 0.65);
        let wing = |t: f32| {
            // A longer look back and ahead than one beat, so that it swings
            // round a bend and does not twitch.
            let step = 0.45;
            let (a, b, c) = (fly(t - step), fly(t), fly(t + step));
            let bank = (c - b).normalize_or_zero().cross((b - a).normalize_or_zero()).y;
            let ends = smoothstep(0., 2., t) * (1. - smoothstep(FLY_S - 2., FLY_S, t));
            Self::flying(b, c - a, bank * 1.1 * ends, t, k)
        };
        let t = t - 1.;
        if t < 0. {
            return Self::shelved(from, -DEEP);
        }
        if t < OUT_S {
            let mut pose = Self::shelved(from, 0.75 * ease(t / OUT_S) - DEEP * (1. - ease(t / OUT_S)));
            blend(&mut pose, wing(0.), smoothstep(OUT_S * 0.62, OUT_S, t));
            return pose;
        }
        let t = t - OUT_S;
        if t < FLY_S {
            return wing(t);
        }
        let home = |slot: Slot, t: f32, deep: f32| {
            let mut pose = wing(FLY_S);
            pose.p = slot.spine - slot.into * 0.75;
            blend(&mut pose, Self::shelved(slot, 0.75), smoothstep(0., 0.7, t));
            let slid = Self::shelved(slot, 0.75 - (0.75 + DEEP * deep) * smoothstep(0.7, 1.5, t));
            if t > 0.7 { slid } else { pose }
        };
        let t = t - FLY_S;
        if !errs {
            return home(to, t, 1.);
        }
        if t < ERR_S - 1.6 {
            // In, a pause, a shudder of the wrong neighbours, out again.
            let mut pose = home(wrong, t, 0.35);
            pose.p += wrong.into * 0.02 * (t * 34.).sin() * smoothstep(1.7, 1.8, t) * (1. - smoothstep(2.1, 2.2, t));
            pose.p -= wrong.into * (0.75 + DEEP * 0.35) * smoothstep(2.2, 2.7, t);
            return pose;
        }
        let over = smoothstep(ERR_S - 1.6, ERR_S - 0.7, t);
        let mut pose = home(to, (t - (ERR_S - 0.7) + 0.7).max(0.7), 1.);
        if over < 1. {
            pose = Self::shelved(wrong, 0.75);
            pose.p = pose.p.lerp(to.spine - to.into * 0.75, over) + Y * 0.1 * (over * PI).sin();
        }
        pose
    }

    /// Whom it follows for a while, and where to.
    fn befriend(&mut self, k: usize, pose: &mut Pose, see: &Seen<'_>, walk: Vec3, t: f32) {
        let busy = self.friends.iter().filter(|f| f.along.is_some()).count();
        let aloft = (1. + OUT_S + 1.5..OUT_S + FLY_S - 6.).contains(&t);
        let friend = &mut self.friends[k];
        friend.rests = (friend.rests - see.dt).max(0.);
        let Some(feet) = see.who.feet else { return };
        let here = pose.p + self.origin;
        let near = feet.distance(self.origin + self.hall) < 16.;
        let free = friend.along.is_none() && friend.rests == 0. && busy < 2 && aloft;
        if free && near && walk.length() > 1. && here.distance(feet) < 7.5 {
            friend.along = Some(0.);
            friend.p = here;
        }
        if let Some(gone) = &mut friend.along {
            *gone += see.dt;
            if *gone > ALONG_S || !near {
                friend.along = None;
                friend.rests = FORGETS_S;
            }
        }
        let want = if friend.along.is_some() { 1. } else { 0. };
        friend.share += (want - friend.share) * (1. - (-see.dt * 1.6).exp());
        if friend.share < 0.004 {
            friend.share = 0.;
            friend.p = here;
            return;
        }
        // Beside the shoulder, and a little behind like somebody shy.
        let ahead = walk.normalize_or_zero();
        let side = if k.is_multiple_of(2) { 1. } else { -1. };
        let bob = (see.now.seconds as f32 * 2.3 + k as f32).sin() * 0.12;
        let goal = feet + Y * (2.05 + bob) + Y.cross(ahead).normalize_or(X) * side * 1.15 - ahead * 0.35;
        let before = friend.p;
        friend.p = friend.p.lerp(goal, 1. - (-see.dt * 2.2).exp());
        let share = ease(friend.share);
        let there = here.lerp(friend.p, share);
        let pace = (friend.p - before) / see.dt.max(1e-3);
        if share > 0.3 && pace.length() > 0.3 {
            let mut own = Self::flying(there - self.origin, pace, 0., see.now.seconds as f32, k);
            own.open += 6.;
            blend(pose, own, smoothstep(0.3, 0.7, share));
        }
        pose.p = there - self.origin;
    }
}

fn blend(pose: &mut Pose, to: Pose, share: f32) {
    pose.p = pose.p.lerp(to.p, share);
    pose.q = pose.q.slerp(to.q, share);
    pose.open += (to.open - pose.open) * share;
    pose.seen |= to.seen && share > 0.;
}

impl Part for Books {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        self.cast.enter(world, 4)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        let walk = match (self.feet, see.who.feet) {
            (Some(a), Some(b)) => ((b - a) / see.dt.max(1e-3)).with_y(0.),
            _ => Vec3::ZERO,
        };
        let walk = if walk.length() > 30. { Vec3::ZERO } else { walk };
        self.feet = see.who.feet;
        for k in 0..self.friends.len() {
            let (n, t) = self.beat(k, see.now.seconds);
            let mut pose = self.pose(k, n, t);
            self.befriend(k, &mut pose, see, walk, t);
            // Heard as it takes off, once a flight.
            if t > 1. + OUT_S && self.heard[k] != n {
                if t < 1.8 + OUT_S {
                    see.heard.push(("palace_book_wings", self.origin + pose.p));
                }
                self.heard[k] = n;
            }
            for id in 3 * k..3 * k + 3 {
                self.cast.show(world, id, pose.seen)?;
            }
            if !pose.seen {
                continue;
            }
            // The boards stand apart by the pages between them.
            let apart = (THICK + BOARD) * SIZE * pose.open.to_radians().sin().max(0.);
            for (i, side) in [1., -1.].into_iter().enumerate() {
                let q = pose.q * Quat::from_rotation_z((side * pose.open).to_radians());
                let hinge = self.origin + pose.p + pose.q * (X * side * apart);
                self.cast.put(world, 3 * k + i, at(hinge).with_rotation(q).with_scale(SIZE))?;
            }
            let back = at(self.origin + pose.p).with_rotation(pose.q);
            self.cast.put(world, 3 * k + 2, back.with_stretch(vec(0.012 + apart, SIZE, SIZE)))?;
        }
        Ok(())
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        Some(self.cast.all().collect())
    }

    fn leave(&mut self, world: &mut World) {
        self.cast.leave(world);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shelves() -> Books {
        let mut slots = vec![];
        for side in [-1., 1.] {
            for i in 0..112 {
                let (j, row) = (i % 14 + 1, i / 14);
                slots.push(Slot { spine: vec(side * 12.2, 2.4 + 0.655 * (row % 4) as f32, [-7., 7.][row / 4] + (j as f32 - 7.5) * 0.369), into: X * side });
            }
        }
        Books {
            cast: Cast::default(),
            origin: Vec3::ZERO,
            hall: Vec3::ZERO,
            round: 5.6,
            high: 2.75,
            slots,
            friends: (0..8).map(|_| Friend::default()).collect(),
            feet: None,
            seed: 8,
            heard: vec![],
        }
    }

    #[test]
    fn both_halves_and_the_back_can_be_bound() {
        let mut rng = Rng::new(1);
        for mesh in [half(1., leathers()[0], &mut rng).unwrap(), half(-1., leathers()[1], &mut rng).unwrap(), back(leathers()[2]).unwrap()] {
            assert!(mesh.build().positions.len() > 40);
        }
    }

    #[test]
    fn a_book_flies_home_without_a_jump_and_never_through_a_head() {
        let b = shelves();
        let mut erred = 0;
        for k in [0, 3, 6] {
            for n in 0..4 {
                erred += usize::from(b.errs(k, n));
                let mut last = b.pose(k, n, 0.);
                for i in 1..(BEAT_S * 30.) as usize {
                    let now = b.pose(k, n, i as f32 / 30.);
                    assert!(now.p.distance(last.p) < 0.24, "book {k} jumps at {i} by {}", now.p.distance(last.p));
                    assert!(now.p.y > 2.1 && now.p.x.abs() < 12.7, "book {k} is at {}", now.p);
                    assert!(now.q.angle_between(last.q) < 0.5, "book {k} snaps round at {i}");
                    last = now;
                }
                assert!(!last.seen, "it is in its shelf when the next flight begins");
                assert!(last.p.distance(b.pose(k, n + 1, 0.).p) < 0.4, "it leaves from where it is");
            }
        }
        assert!(erred > 0);
    }
}
