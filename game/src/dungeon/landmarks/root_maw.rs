//! The Root-Maw Abyss: what House Drath has built into the great roots (cords that carry shadow up
//! them, a tap, a store of thread, the loom), and what was there before it (the singers' hall, the
//! last taproot in its black pool).
use super::forms::{boss, dimmed};
use super::hewn::{block, SAWN};
use super::room::Room;
use super::wild::web;
use super::works::{cord, jar, roof_over, Foot, Works};
use super::*;
use solvane_areas::noise::Rng;

fn oak() -> Color {
    rgb(142, 118, 98)
}
fn black_wood() -> Color {
    rgb(74, 62, 74)
}
fn clay() -> Color {
    rgb(150, 112, 92)
}
fn violet() -> Color {
    rgb(172, 84, 255)
}
fn amber() -> Color {
    rgb(255, 184, 96)
}
fn thread() -> Color {
    rgb(96, 70, 122)
}
fn linen() -> Color {
    rgb(196, 186, 160)
}

/// How far a set piece stays from doors, notes, chests and people (m).
const BERTH_M: f32 = 2.6;

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    binding_post(&mut k)?;
    tap(&mut k, "scar", 5)?;
    tap(&mut k, "conch", 3)?;
    thread_store(&mut k)?;
    loom(&mut k)?;
    poison(&mut k)?;
    song_hall(&mut k)?;
    song_well(&mut k)?;
    wardens_hollow(&mut k)?;
    lamp_bearers(&mut k)?;
    cap_stall(&mut k)?;
    taproot(&mut k)?;
    Ok(k.art)
}

/// One piece of work against a wall: `a` metres to the right of its middle, `y` up, `b` out of the wall.
struct Stand<'a> {
    room: Room<'a>,
    at: Vec3,
    side: Vec3,
    out: Vec3,
    m: Casting,
    g: Rng,
}

impl<'a> Stand<'a> {
    /// At `foot`, on the floor there.
    fn new(k: &mut Works<'a>, room: Room<'a>, foot: Foot) -> EngineResult<Self> {
        let at = room.floor(foot.at).ok_or_else(|| bad(format!("no floor for a set piece at {:?}", foot.at)))?;
        let g = Rng::new(k.rng.next_u64());
        Ok(Self { room, at, side: Y.cross(foot.out), out: foot.out, m: Casting::default(), g })
    }

    /// The best place in the room `id`: the one farthest from everything one has to reach.
    fn best(k: &mut Works<'a>, id: &str, inset: f32, berth: f32) -> EngineResult<Self> {
        let room = k.room(id)?;
        let foot = free(k, &room, inset, berth).into_iter().next();
        let foot = foot.ok_or_else(|| bad(format!("{id}: no free wall for a set piece")))?;
        Self::new(k, room, foot)
    }

    fn p(&self, a: f32, y: f32, b: f32) -> Vec3 {
        self.at + self.side * a + Y * y + self.out * b
    }

    fn piece(&mut self, [a, y, b]: [f32; 3], half: [f32; 3], tint: Color) -> EngineResult<()> {
        let c = self.p(a, y, b);
        block(&mut self.m.enamel, c, [self.side, Y, self.out], Vec3::from_array(half), tint, SAWN, &mut self.g)
    }

    fn stop(&mut self, [a, y, b]: [f32; 3], half: [f32; 3]) {
        let yaw = flat::yaw_of(self.out);
        let c = self.p(a, y, b);
        self.m.turned.push((Place::new(c.x, c.y, c.z).with_yaw_deg(yaw), Vec3::from_array(half)));
    }

    /// A table of three boards on four legs.
    fn table(&mut self, [a, b]: [f32; 2], half: [f32; 2], y: f32, tint: Color) -> EngineResult<()> {
        let w = half[1] / 3.;
        for i in 0..3 {
            let long = half[0] * self.g.range([0.96, 1.]);
            let shade = dimmed(tint, 0.85 + 0.1 * i as f32);
            self.piece([a, y, b + (i as f32 - 1.) * w * 2.], [long, 0.035, w * 0.95], shade)?;
        }
        for s in BOTH {
            for e in BOTH {
                self.piece([a + s * (half[0] - 0.12), y * 0.5 - 0.04, b + e * (half[1] - 0.1)], [0.05, y * 0.5, 0.05], dimmed(tint, 0.7))?;
            }
        }
        self.stop([a, y * 0.5, b], [half[0], y * 0.5, half[1]]);
        Ok(())
    }

    /// Lamp light with its flame at `y`, on a post with a foot.
    fn post_lamp(&mut self, [a, b]: [f32; 2], color: Color, power: f32) -> EngineResult<()> {
        self.piece([a, 1.05, b], [0.05, 1.1, 0.05], black_wood())?;
        let p = self.p(a, 2.2, b);
        turned(&mut self.m.bronze, p, [(-0.06, 0.12, 0.), (0., 0.13, 0.), (0.02, 0.02, 0.)], 8, iron())?;
        turned(&mut self.m.light, p, [(0.02, 0.06, 0.), (0.14, 0.085, 0.), (0.27, 0.05, 0.), (0.3, 0., 0.)], 8, color)?;
        self.m.lamps.push((p + Y * 0.35 + self.out * 0.2, color, power, 9.));
        self.stop([a, 1.1, b], [0.09, 1.1, 0.09]);
        Ok(())
    }

    fn done(self, k: &mut Works) -> EngineResult<()> {
        k.lay(self.m, vec![self.room.place()])
    }
}

/// Free spots at the walls, the one farthest from notes, chests, doors and people first.
fn free(k: &Works, room: &Room, inset: f32, berth: f32) -> Vec<Foot> {
    let world = room.place().to_matrix();
    let file = k.w.file();
    let mut kept: Vec<Vec3> = k.w.fixtures().map(|f| Vec3::from_array(f.at)).collect();
    kept.extend(file.people.iter().map(|p| Vec3::from_array(p.at)));
    let clear = |f: &Foot| {
        let p = world.transform_point3(f.at);
        let near = kept.iter().filter(|q| (q.y - p.y).abs() < 3.).map(|q| flat::dist(*q, p));
        near.fold(f32::INFINITY, f32::min)
    };
    let mut feet: Vec<(f32, Foot)> = (k.feet_in(room, 40, inset, berth).into_iter())
        .filter(|f| room.floor(f.at).is_some())
        .map(|f| (clear(&f), f))
        .filter(|(d, _)| *d > BERTH_M)
        .collect();
    feet.sort_by(|a, b| b.0.min(20.).total_cmp(&a.0.min(20.)));
    feet.into_iter().map(|(_, f)| f).collect()
}

/// Spots for `n` things, at least `apart` metres from each other.
fn spread(feet: Vec<Foot>, n: usize, apart: f32) -> Vec<Foot> {
    let mut taken: Vec<Foot> = vec![];
    for f in feet {
        if taken.len() < n && taken.iter().all(|t| t.at.distance(f.at) > apart) {
            taken.push(f);
        }
    }
    taken
}

/// A cord that shines, thinner at its ends.
fn vein(m: &mut Mesh, a: Vec3, b: Vec3, slack: f32, r: f32) -> EngineResult<()> {
    cord(m, a, b, [slack, r], violet())
}

/// Cords in the wall, a wedge that holds the bark open, and the jar that drips into it.
fn tap(k: &mut Works, id: &str, n: usize) -> EngineResult<()> {
    let room = k.room(id)?;
    let feet = spread(free(k, &room, 0.7, 3.), n, 3.);
    if feet.is_empty() {
        return Err(bad(format!("{id}: no wall to tap")));
    }
    for (i, foot) in feet.into_iter().enumerate() {
        let mut s = Stand::new(k, k.room(id)?, foot)?;
        let high = 2.1 + 0.3 * (i % 3) as f32;
        let wall = |s: &Stand, a: f32, y: f32| s.room.wall(s.p(a, y, 0.4), -s.out, 6.).unwrap_or(s.p(a, y, -0.6)) - s.out * 0.12;
        let tapped = wall(&s, 0., high);
        jar(&mut s.m.stone, s.at, 0.95, false, clay())?;
        s.stop([0., 0.48, 0.], [0.33, 0.48, 0.33]);
        let mouth = s.p(0., 0.93, 0.);
        turned(&mut s.m.light, mouth, [(0., 0.16, 0.), (0.01, 0., 0.)], 12, violet())?;
        vein(&mut s.m.light, tapped, mouth, 0.05, 0.025)?;
        for t in 0..5 {
            let a = (t as f32 - 2.) * 0.34;
            let y = high + 0.5 + s.g.range([0., 0.9]);
            let far = wall(&s, a * 1.9, y);
            vein(&mut s.m.light, tapped, far, -0.05, 0.02)?;
        }
        s.m.lamps.push((s.p(0., 1.5, 0.8), violet(), 1.5, 6.5));
        s.done(k)?;
    }
    Ok(())
}

/// Where the two who guard the crown sit: a table with cords on it, spools, a lamp of the house.
fn binding_post(k: &mut Works) -> EngineResult<()> {
    let mut s = Stand::best(k, "drath_blind", 1.1, 3.2)?;
    s.table([0., 0.], [1.1, 0.42], 0.8, black_wood())?;
    for i in 0..4 {
        spool(&mut s, -0.75 + i as f32 * 0.42, 0.835, 0.05, i % 2 == 0)?;
    }
    s.post_lamp([1.5, -0.1], violet(), 2.2)?;
    s.done(k)
}

/// Thread on a reel, standing.
fn spool(s: &mut Stand, a: f32, y: f32, b: f32, shines: bool) -> EngineResult<()> {
    let p = s.p(a, y, b);
    turned(&mut s.m.enamel, p, [(0., 0.13, 0.), (0.03, 0.13, 0.), (0.035, 0.03, 0.), (0.27, 0.03, 0.), (0.275, 0.13, 0.), (0.305, 0.13, 0.), (0.306, 0., 0.)], 12, oak())?;
    let (m, tint) = if shines { (&mut s.m.light, dimmed(violet(), 0.6)) } else { (&mut s.m.cloth, thread()) };
    turned(m, p, [(0.04, 0.1, 0.), (0.15, 0.115, 0.), (0.265, 0.1, 0.)], 12, tint)
}

/// Racks of thread along the walls of the store.
fn thread_store(k: &mut Works) -> EngineResult<()> {
    let room = k.room("silt")?;
    let feet = spread(free(k, &room, 0.75, 3.4), 3, 4.5);
    if feet.is_empty() {
        return Err(bad("silt: no wall for a rack"));
    }
    for foot in feet {
        let mut s = Stand::new(k, k.room("silt")?, foot)?;
        for e in BOTH {
            s.piece([e * 1.35, 1.1, 0.], [0.06, 1.15, 0.22], black_wood())?;
        }
        for row in 0..4 {
            let y = 0.35 + row as f32 * 0.55;
            s.piece([0., y, 0.], [1.3, 0.03, 0.2], oak())?;
            for i in 0..6 {
                if s.g.f32() < 0.78 {
                    let (a, shines) = (-1.05 + i as f32 * 0.42, s.g.f32() < 0.3);
                    if row < 3 {
                        spool(&mut s, a, y + 0.03, 0., shines)?;
                    }
                }
            }
        }
        s.stop([0., 1.1, 0.], [1.41, 1.1, 0.24]);
        s.m.lamps.push((s.p(0., 1.4, 1.), violet(), 1.2, 6.));
        s.done(k)?;
    }
    Ok(())
}

/// The loom of the Arch-Weaver: twice as high as a person, strung with light, with a veil half
/// finished on it, and webs in the corners of its hall that nobody wove by hand.
fn loom(k: &mut Works) -> EngineResult<()> {
    let mut s = Stand::best(k, "spinner", 2.2, 4.6)?;
    let (wide, high) = (2.5, 5.2);
    for e in BOTH {
        s.piece([e * wide, high * 0.5, 0.], [0.17, high * 0.5 + 0.1, 0.2], black_wood())?;
        s.piece([e * wide, 0.12, 0.35], [0.2, 0.16, 0.85], black_wood())?;
        s.stop([e * wide, high * 0.5, 0.], [0.2, high * 0.5, 0.24]);
    }
    for (y, r) in [(high - 0.25, 0.16), (0.75, 0.13)] {
        s.piece([0., y, 0.], [wide - 0.1, r, r], dimmed(oak(), 0.8))?;
    }
    s.piece([0., 2.5, 0.42], [wide + 0.2, 0.06, 0.09], oak())?;
    for i in 0..46 {
        let a = -wide + 0.35 + i as f32 * (2. * wide - 0.7) / 45.;
        let end = if s.g.f32() < 0.12 { s.g.range([0.3, 0.8]) } else { 1. };
        let (top, foot) = (s.p(a, high - 0.4, 0.17), s.p(a, 0.86, 0.15));
        let m = if i % 5 == 0 { &mut s.m.light } else { &mut s.m.cloth };
        let tint = if i % 5 == 0 { violet() } else { thread() };
        cord(m, top, top.lerp(foot, end), [0., 0.011], tint)?;
    }
    // The veil, from the foot up as far as she has come.
    let mid = s.p(0., 1.62, 0.21);
    block(&mut s.m.cloth, mid, [s.side, Y, s.out], Vec3::new(wide - 0.42, 0.78, 0.012), rgb(78, 54, 112), SAWN, &mut s.g)?;
    s.stop([0., 1.3, 0.1], [wide, 1.3, 0.3]);
    for i in 0..5 {
        spool(&mut s, -1.2 + i as f32 * 0.6, 0., 1.15, i % 2 == 0)?;
    }
    s.m.lamps.push((s.p(0., 3., 1.7), violet(), 4.5, 13.));
    s.done(k)?;
    let room = k.room("spinner")?;
    let feet = spread(free(k, &room, 0.6, 3.5), 5, 5.);
    let mut m = Casting::default();
    for f in feet.into_iter().skip(1) {
        let side = Y.cross(f.out);
        let c = f.at + Y * 3.2 + f.out * 0.5;
        // In the wall at both ends, so that its long spokes hold on to something.
        let reach = |d: Vec3| room.wall(c, d, 9.).map(|p| p.distance(c) + 0.2);
        let (Some(l), Some(r)) = (reach(side), reach(-side)) else { continue };
        let u = l.min(r).min(3.);
        if l.max(r) < 4.5 {
            web(&mut m.cloth, c, [side * u, Y * 1.9], l.max(r) / u, 0.12, &mut k.rng)?;
        }
    }
    k.lay(m, vec![room.place()])
}

/// Casks and jars of what the house feeds the roots.
fn poison(k: &mut Works) -> EngineResult<()> {
    let room = k.room("poison_store")?;
    let feet = spread(free(k, &room, 0.75, 2.6), 4, 1.7);
    for (i, foot) in feet.into_iter().enumerate() {
        let mut s = Stand::new(k, k.room("poison_store")?, foot)?;
        for j in 0..3 {
            let (a, h) = ((j as f32 - 1.) * 0.52, s.g.range([0.6, 0.85]));
            let p = s.p(a, 0., 0.1 * (j % 2) as f32);
            jar(&mut s.m.stone, p, h, (i + j) % 5 == 4, clay())?;
            turned(&mut s.m.light, p + Y * (h * 0.86), [(0., h * 0.15, 0.), (0.008, 0., 0.)], 10, dimmed(violet(), 0.8))?;
        }
        s.stop([0., 0.4, 0.05], [0.8, 0.4, 0.33]);
        if i == 0 {
            s.m.lamps.push((s.p(0., 1.2, 0.9), violet(), 1.8, 7.));
        }
        s.done(k)?;
    }
    Ok(())
}

/// Where the singers learned their verses: benches grown out of the root round the place where one
/// stood to sing, and their lamp, which still burns.
fn song_hall(k: &mut Works) -> EngineResult<()> {
    let room = k.room("song_hall")?;
    let feet = spread(free(k, &room, 1.1, 2.7), 3, 2.6);
    for (i, foot) in feet.into_iter().enumerate() {
        let mut s = Stand::new(k, k.room("song_hall")?, foot)?;
        let path: [(Vec3, f32); 5] = std::array::from_fn(|j| {
            let t = j as f32 * 0.5 - 1.;
            (s.p(t * 1.15, 0.3 - 0.5 * t.abs().powi(4), -0.1 * t * t), 0.2)
        });
        forms::root(&mut s.m.enamel, path, 0.25, oak())?;
        s.stop([0., 0.24, 0.], [1., 0.24, 0.22]);
        if i == 0 {
            s.post_lamp([1.6, -0.25], amber(), 3.)?;
        }
        s.done(k)?;
    }
    Ok(())
}

/// A round well with a rim of root, and a cup beside it.
fn song_well(k: &mut Works) -> EngineResult<()> {
    let mut s = Stand::best(k, "song_well", 1.5, 2.9)?;
    let c = s.at;
    turned(&mut s.m.stone, c, [(-0.05, 1., 0.03), (0.3, 0.96, 0.03), (0.62, 0.98, 0.03), (0.68, 0.9, 0.02), (0.66, 0.72, 0.), (0.4, 0.7, 0.), (0.38, 0., 0.)], 22, rgb(150, 142, 128))?;
    turned(&mut s.m.lens, c, [(0.5, 0.7, 0.), (0.505, 0., 0.)], 22, rgb(60, 92, 96))?;
    s.stop([0., 0.34, 0.], [0.9, 0.34, 0.9]);
    s.post_lamp([1.45, -0.6], amber(), 2.6)?;
    s.done(k)
}

/// A bed of leaves, and eleven hundred knots.
fn wardens_hollow(k: &mut Works) -> EngineResult<()> {
    let mut s = Stand::best(k, "wardens_hollow", 0.9, 2.4)?;
    s.piece([0., 0.16, 0.], [1.0, 0.18, 0.42], dimmed(oak(), 0.8))?;
    s.piece([0., 0.36, 0.02], [0.94, 0.05, 0.38], rgb(112, 124, 84))?;
    s.stop([0., 0.21, 0.], [1., 0.21, 0.44]);
    let (a, b) = (s.p(-1.1, 2.2, -0.2), s.p(1.1, 2.3, -0.2));
    let hold = |s: &Stand, p: Vec3, d: Vec3| s.room.wall(p, d, 9.).unwrap_or(p) + d * 0.1;
    let (a, b) = (hold(&s, a, -s.side), hold(&s, b, s.side));
    cord(&mut s.m.cloth, a, b, [0.3, 0.02], linen())?;
    for i in 1..40 {
        let t = i as f32 / 40.;
        let p = a.lerp(b, t) - Y * 0.3 * 4. * t * (1. - t);
        boss(&mut s.m.cloth, p, 0.045, linen())?;
    }
    s.post_lamp([1.5, 0.1], amber(), 2.2)?;
    s.done(k)
}

/// The lamp of the four who came down before.
fn lamp_bearers(k: &mut Works) -> EngineResult<()> {
    let mut s = Stand::best(k, "lamp_camp", 1., 2.6)?;
    s.table([0., 0.], [0.7, 0.35], 0.6, oak())?;
    s.post_lamp([1.05, 0.1], amber(), 4.)?;
    for i in 0..3 {
        let p = s.p(-0.45 + i as f32 * 0.32, 0.635, 0.05);
        turned(&mut s.m.bronze, p, [(0., 0.07, 0.), (0.03, 0.08, 0.), (0.05, 0.05, 0.), (0.2, 0.05, 0.), (0.24, 0.07, 0.), (0.26, 0., 0.)], 8, gold())?;
    }
    s.done(k)
}

/// The dealer's counter, with what is on sale, under an orange lamp.
fn cap_stall(k: &mut Works) -> EngineResult<()> {
    let room = k.room("cap_stall")?;
    let person = k.w.file().people.first().ok_or_else(|| bad("nobody keeps the stall"))?;
    let to = room.place().to_matrix().inverse();
    let yaw = Vec3::new(person.yaw_deg.to_radians().sin(), 0., person.yaw_deg.to_radians().cos());
    let out = to.transform_vector3(yaw).normalize();
    let at = (to.transform_point3(Vec3::from_array(person.at)) + out * 1.15).with_y(0.);
    let mut s = Stand::new(k, room, Foot { at, out })?;
    s.table([0., 0.], [1.25, 0.36], 0.88, oak())?;
    for i in 0..7 {
        let (a, r) = (-1. + i as f32 * 0.33, s.g.range([0.09, 0.15]));
        let foot = s.p(a, 0.915, 0.08 * (i % 3) as f32 - 0.08);
        let tall = r * 1.2;
        turned(&mut s.m.cloth, foot, [(0., r * 0.4, 0.), (tall, r * 0.28, 0.), (tall + 0.01, 0., 0.)], 8, linen())?;
        let hue = [rgb(214, 104, 62), rgb(150, 96, 190), rgb(226, 190, 110)][i % 3];
        forms::toadstool(&mut s.m.cloth, foot + Y * tall, r, [hue, dimmed(hue, 1.15), linen()])?;
    }
    s.post_lamp([1.6, -0.2], amber(), 3.4)?;
    s.done(k)
}

/// The last of the taproot: down out of the roof into the black water, with the cords of the house
/// round it. The Leviathan lies at its foot.
fn taproot(k: &mut Works) -> EngineResult<()> {
    let room = k.room("black_pool")?;
    // Off the middle, where nobody walks round it.
    let foot = Vec3::new(-room.size.x * 0.3, 0., -room.size.z * 0.42);
    let roof = roof_over(&room, foot.x, foot.z) + 1.;
    let mut m = Casting::default();
    let lean = |t: f32| foot + X * (3. * t * t) + Z * (1.6 * (t * 4.).sin() * t) + Y * (roof * t - 1.2 * (1. - t));
    let path: [(Vec3, f32); 9] = std::array::from_fn(|i| {
        let t = i as f32 / 8.;
        (lean(t), 1.25 + 0.75 * t + 0.6 * (1. - t).powi(6))
    });
    forms::root(&mut m.enamel, path, 0.7, oak())?;
    for i in 0..7 {
        let a = i as f32 * TAU / 7. + 0.4;
        let d = X * a.cos() + Z * a.sin();
        let path = [(lean(0.2) + d * 0.7, 0.42), (lean(0.09) + d * 1.9, 0.36), (foot + d * 3.1 + Y * 0.2, 0.26), (foot + d * 4.4 - Y * 0.9, 0.12)];
        forms::root(&mut m.enamel, path, 0.6, dimmed(oak(), 0.9))?;
    }
    // Three cords wind up it.
    for i in 0..3 {
        let path: [(Vec3, f32); 41] = std::array::from_fn(|j| {
            let t = j as f32 / 40.;
            let a = TAU * (t * 2.2 + i as f32 / 3.);
            let r = 1.33 + 0.75 * t + 0.62 * (1. - t).powi(6);
            (lean(t) + (X * a.cos() + Z * a.sin()) * r, 0.07)
        });
        forms::root(&mut m.light, path, 0., dimmed(violet(), 0.8))?;
    }
    for (t, power) in [(0.12, 5.), (0.45, 6.)] {
        m.lamps.push((lean(t) + (X + Z).normalize() * 3.4, violet(), power, 15.));
    }
    m.stops.push((foot + Y * 3., Vec3::new(1.5, 4.2, 1.5)));
    let mut trunk = std::mem::take(&mut m.enamel);
    super::roots::bark()?.apply_triplanar(&mut trunk)?;
    k.show(trunk, vec![room.place()]);
    k.lay(m, vec![room.place()])
}
