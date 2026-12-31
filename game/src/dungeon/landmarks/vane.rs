//! Sunken Vane's Crossing: the houses of the street whose people still keep house. Round each
//! real door stands the front of a house, lit upstairs, and behind it one room that says who
//! lives there. The midwife's is the only one without a lamp.
use super::drowned::{drowned_glow, Front, Glow};
use super::forms::{boss, dimmed};
use super::hewn::{block, SAWN, SPLIT};
use super::room::Room;
use super::works::{cord, drift, jar, rope, Works};
use super::*;
use solvane_areas::noise::Rng;

/// Half as wide as a front, and half as wide as the porch in its middle (m).
const FRONT_M: f32 = 3.95;
const PORCH_M: f32 = 2.0;
const STOREYS_M: [f32; 2] = [3.4, 2.7];
/// Where the ceiling beams of a house lie over its floor, and a height that is in the peat over
/// every one of these rooms (m).
const BEAMS_M: f32 = 4.35;
const PEAT_M: f32 = 5.9;

/// The house, the room it looks out into, and the way out of its door (x, z).
const HOUSES: [(&str, &str, [f32; 2]); 9] = [
    ("ferryman", "ferry_row", [1., 0.]),
    ("weaver", "drowned_street", [1., 0.]),
    ("eel_wife", "drowned_street", [1., 0.]),
    ("midwife", "drowned_street", [-1., 0.]),
    ("sawyer", "drowned_street", [-1., 0.]),
    ("miller", "drowned_street", [-1., 0.]),
    ("sexton", "chapel_yard", [0., -1.]),
    ("scribe", "reeves_court", [0., -1.]),
    ("widow", "reeves_court", [0., 1.]),
];

fn oak() -> Color {
    rgb(150, 128, 104)
}
fn pale() -> Color {
    rgb(190, 168, 136)
}
fn linen() -> Color {
    rgb(196, 190, 168)
}
fn wax() -> Color {
    rgb(226, 220, 190)
}
fn silver() -> Color {
    rgb(182, 188, 196)
}
/// The lamps of the drowned, and the one lamp that is not.
fn green() -> Color {
    rgb(140, 240, 150)
}
/// Their light on plaster, indoors.
fn pale_green() -> Color {
    rgb(184, 238, 178)
}
fn amber() -> Color {
    rgb(255, 186, 104)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    for (id, street, out) in HOUSES {
        let out = Vec3::new(out[0], 0., out[1]);
        let house = format!("house_{id}");
        front(&mut k, &house, street, out, (id != "midwife").then(drowned_glow))?;
        let room = k.room(&house)?;
        let mut h = House::new(room, out);
        h.plaster(&mut k)?;
        h.boards(&mut k)?;
        h.beams(&mut k)?;
        match id {
            "ferryman" => h.ferryman()?,
            "weaver" => h.weaver()?,
            "eel_wife" => h.eel_wife(&mut k)?,
            "midwife" => h.midwife()?,
            "sawyer" => h.sawyer()?,
            "miller" => h.miller(&mut k)?,
            "sexton" => h.sexton()?,
            "scribe" => h.scribe(&mut k)?,
            _ => h.widow()?,
        }
        h.done(&mut k)?;
    }
    let mut h = House::new(k.room("cradle_room")?, -X);
    h.plaster(&mut k)?;
    h.boards(&mut k)?;
    h.beams(&mut k)?;
    h.cradle_room()?;
    h.done(&mut k)?;
    let mut h = House::new(k.room("eel_cellar")?, -Z);
    h.eel_cellar(&mut k)?;
    h.done(&mut k)?;
    let mut h = House::new(k.room("strong_room")?, -X);
    h.strong_room()?;
    h.done(&mut k)?;
    Ok(k.art)
}

/// The front of the house whose room is `id`, round the mouth of its door way. `out` and all it
/// is made of are the map's metres. Without a `glow` nobody lives there.
pub(super) fn front(k: &mut Works, id: &str, street: &str, out: Vec3, glow: Option<Glow>) -> EngineResult<()> {
    let street = k.room(street)?;
    // All of it stands in the frame of the room behind, however the street is turned.
    let room = k.room(id)?;
    let side = Y.cross(out).normalize();
    let from = out * (street.mid - room.mid).dot(out) + Y * (street.mid.y - room.mid.y);
    // The street's wall on both sides of the way: the front stands clear of the nearer one.
    let near = BOTH.iter().filter_map(|s| room.wall(from + side * *s * 3.1 + Y * 1.8, -out, 40.)).map(|p| p.dot(out)).reduce(f32::max);
    let near = near.ok_or_else(|| bad(format!("{id}: no wall for the front of the house")))?;
    let f = Front { foot: from + out * (near + 0.5 - from.dot(out)) - Y * 0.1, side, up: Y, out, half: FRONT_M, storeys: STOREYS_M };
    let mut m = Casting::default();
    let dark = |k: &mut Works| dimmed(oak(), k.rng.range([0.6, 1.05]));
    let shade = rgb(255, 250, 236).lerp(rgb(206, 198, 170), k.rng.f32());
    let [low, high] = f.storeys;
    let panel = (FRONT_M - PORCH_M) * 0.5;
    for s in BOTH {
        // The ground floor beside the porch, its posts and its brace.
        let x = s * (PORCH_M + panel);
        block(&mut m.stone, f.at(x, low * 0.5, -0.75), f.axes(), Vec3::new(panel, low * 0.5, 0.75), shade, SAWN, &mut k.rng)?;
        m.stops.push((f.at(x, low * 0.5, -0.7), (f.side * panel + f.out * 0.8).abs() + Y * low * 0.5));
        for x in [PORCH_M + 0.02, FRONT_M - 0.08] {
            m.joist(f.at(s * x, 0., 0.02), f.at(s * x, low, 0.02), 0.28, dark(k))?;
        }
        m.joist(f.at(s * (PORCH_M + 0.2), low * 0.52, 0.), f.at(s * (FRONT_M - 0.1), low * 0.52, 0.), 0.18, dark(k))?;
        m.joist(f.at(s * (PORCH_M + 0.2), 0.2, -0.02), f.at(s * (FRONT_M - 0.2), low * 0.5, -0.02), 0.17, dark(k))?;
        // Boards along the porch, back to the door.
        for i in 0..4 {
            let y = 0.4 + i as f32 * 0.78;
            m.joist(f.at(s * (PORCH_M - 0.02), y, 0.), f.at(s * (PORCH_M + 0.1), y, -1.5), 0.15, dark(k))?;
        }
    }
    // The upper floor stands out over the porch.
    let z = 0.42;
    block(&mut m.stone, f.at(0., low + high * 0.5, z - 0.95), f.axes(), Vec3::new(FRONT_M, high * 0.5, 0.95), shade, SAWN, &mut k.rng)?;
    for y in [low + 0.08, low + high - 0.1] {
        m.joist(f.at(-FRONT_M - 0.14, y, z + 0.02), f.at(FRONT_M + 0.14, y, z + 0.02), 0.28, dark(k))?;
    }
    for i in 0..9 {
        let x = (i as f32 / 4. - 1.) * (FRONT_M - 0.3);
        m.joist(f.at(x, low - 0.02, -0.4), f.at(x, low - 0.02, 0.64), 0.19, dark(k))?;
    }
    for x in [-1., -0.34, 0.34, 1.] {
        m.joist(f.at(x * (FRONT_M - 0.1), low + 0.2, z), f.at(x * (FRONT_M - 0.1), low + high - 0.2, z), 0.23, dark(k))?;
    }
    for x in [-0.67, 0.67] {
        m.window(&f, Vec3::new(x * FRONT_M, low + high * 0.54, z), [0.62, 0.6], glow, &mut k.rng)?;
    }
    for s in BOTH {
        m.joist(f.at(s * 1.2, low + 0.25, z - 0.02), f.at(s * 0.1, low + high - 0.25, z - 0.02), 0.16, dark(k))?;
    }
    eaves(&mut m, &f, k)?;
    if let Some(glow) = glow {
        let hook = f.at(PORCH_M + 0.05, 2.62, 0.14);
        m.joist(hook, hook + f.out * 0.62, 0.06, iron())?;
        m.joist(hook - Y * 0.35, hook + f.out * 0.36, 0.045, iron())?;
        m.lantern(hook + f.out * 0.5 - Y * 0.37, glow)?;
    } else {
        // An empty hook.
        let hook = f.at(PORCH_M + 0.05, 2.62, 0.14);
        m.joist(hook, hook + f.out * 0.62, 0.06, iron())?;
    }
    k.lay(m, vec![room.place()])
}

/// What is left of the roof under the peat: a plate, rafters and shingles.
fn eaves(m: &mut Casting, f: &Front, k: &mut Works) -> EngineResult<()> {
    let base = f.storeys[0] + f.storeys[1];
    m.joist(f.at(-f.half - 0.2, base + 0.18, 0.28), f.at(f.half + 0.2, base + 0.18, 0.28), 0.4, dimmed(oak(), 0.8))?;
    for i in 0..5 {
        let x = (i as f32 * 0.5 - 1.) * (f.half + 0.1);
        m.joist(f.at(x, base + 0.08, 0.86), f.at(x, base + 1.02, -0.66), 0.15, dimmed(oak(), 0.7))?;
    }
    let mut x = -f.half - 0.3;
    while x < f.half + 0.2 {
        let long = k.rng.range([0.3, 0.55]);
        if k.rng.f32() < 0.88 {
            let tip = f.at(x + long * 0.5, base + 0.1 + k.rng.range([-0.12, 0.05]), 0.98 + k.rng.range([-0.2, 0.15]));
            let back = f.at(x + long * 0.5, base + 1.05, -0.6);
            let run = (tip - back).normalize();
            let turned = [f.side, run.cross(f.side).normalize(), run];
            let half = Vec3::new(long * 0.48, 0.035, tip.distance(back) * 0.5);
            block(&mut m.enamel, (tip + back) * 0.5, turned, half, rgb(112, 96, 76), SAWN, &mut k.rng)?;
        }
        x += long;
    }
    Ok(())
}

/// The two level ways of a house: along its door wall and from the door back into it.
#[derive(Clone, Copy)]
pub(super) struct Ways {
    pub along: Vec3,
    pub back: Vec3,
}

impl Ways {
    pub fn at(&self, a: f32, y: f32, b: f32) -> Vec3 {
        self.along * a + self.back * b + Y * y
    }
}

/// One room of a house, in its own metres: `a` along, `b` back, from its middle.
pub(super) struct House<'a> {
    pub room: Room<'a>,
    pub on: Ways,
    /// The drawn walls: left and right of the middle, and the back.
    pub walls: [f32; 3],
    pub m: Casting,
    silver: Mesh,
}

impl<'a> House<'a> {
    pub fn new(room: Room<'a>, out: Vec3) -> Self {
        let (along, back) = (Y.cross(out), -out);
        // The nearest of several looks, so that nothing stands in a bulge of the wall.
        let look = |dir: Vec3| {
            let side = dir.cross(Y);
            let hits = [-2.4, -1.2, 1.2, 2.4].map(|s| {
                let hit = room.wall(side * s + Y * 1.3, dir, 12.);
                hit.map_or(f32::INFINITY, |p| p.dot(dir))
            });
            hits.into_iter().fold(f32::INFINITY, f32::min).min(9.)
        };
        let walls = [look(-along), look(along), look(back)];
        Self { room, on: Ways { along, back }, walls, m: Casting::default(), silver: Mesh::new() }
    }

    /// A sawn piece with its middle at `c`, `half` along, up and back. It stops nobody.
    pub fn piece(&mut self, c: [f32; 3], half: [f32; 3], tint: Color, k: &mut Rng) -> EngineResult<()> {
        let c = self.on.at(c[0], c[1], c[2]);
        block(&mut self.m.enamel, c, [self.on.along, Y, -self.on.back], Vec3::from_array(half), tint, SAWN, k)
    }

    /// Whoever walks is stopped by this box.
    pub fn stop(&mut self, c: [f32; 3], half: [f32; 3]) {
        let c = self.on.at(c[0], c[1], c[2]);
        let half = (self.on.along * half[0] + self.on.back * half[2]).abs() + Y * half[1];
        self.m.stops.push((c, half));
    }

    /// Four legs and a top of three boards: `at` its middle, `half` as wide and deep, `y` high.
    pub fn table(&mut self, at: [f32; 2], half: [f32; 2], y: f32, tint: Color, k: &mut Rng) -> EngineResult<()> {
        for i in 0..3 {
            let b = at[1] + (i as f32 - 1.) * half[1] * 0.67;
            self.piece([at[0], y - 0.035, b], [half[0], 0.035, half[1] * 0.325], dimmed(tint, k.range([0.75, 1.05])), k)?;
        }
        for s in BOTH {
            for e in BOTH {
                self.piece([at[0] + s * (half[0] - 0.12), (y - 0.07) * 0.5, at[1] + e * (half[1] - 0.1)], [0.05, (y - 0.07) * 0.5, 0.05], dimmed(tint, 0.7), k)?;
            }
        }
        self.stop([at[0], y * 0.5, at[1]], [half[0], y * 0.5, half[1]]);
        Ok(())
    }

    /// Boards on the back wall, `n` of them from `y` up, and the uprights that hold them.
    pub fn shelves(&mut self, a: f32, half: f32, y: f32, n: usize, k: &mut Rng) -> EngineResult<f32> {
        let b = self.walls[2] - 0.34;
        let top = y + (n - 1) as f32 * 0.55;
        for i in 0..n {
            self.piece([a, y + i as f32 * 0.55, b], [half, 0.03, 0.24], dimmed(oak(), k.range([0.7, 1.])), k)?;
        }
        for s in BOTH {
            self.piece([a + s * half, (top + 0.3) * 0.5, b], [0.04, (top + 0.3) * 0.5, 0.26], dimmed(oak(), 0.7), k)?;
        }
        self.stop([a, (top + 0.3) * 0.5, b], [half + 0.04, (top + 0.3) * 0.5, 0.26]);
        Ok(b)
    }

    /// A lantern that hangs from the ceiling on its cord, over `a`, `b`.
    pub fn lamp(&mut self, a: f32, b: f32, color: Color, power: f32) -> EngineResult<()> {
        let p = self.on.at(a, 2.75, b);
        let roof = super::works::roof_over(&self.room, p.x, p.z).max(PEAT_M);
        cord(&mut self.m.enamel, p + Y * 0.34, p.with_y(roof + 0.1), [0., 0.014], rgb(120, 104, 80))?;
        for (y, r, h) in [(-0.2, 0.12, 0.05), (0.17, 0.12, 0.05)] {
            turned(&mut self.m.bronze, p + Y * y, [(0., r, 0.), (h, r, 0.), (h + 0.1, 0.02, 0.)], 6, iron())?;
        }
        turned(&mut self.m.light, p, [(-0.15, 0.085, 0.), (0., 0.105, 0.), (0.17, 0.085, 0.)], 6, color)?;
        self.m.lamps.push((p - Y * 0.3, color, power, 9.));
        Ok(())
    }

    /// A stool with three legs.
    pub fn stool(&mut self, a: f32, b: f32) -> EngineResult<()> {
        let c = self.on.at(a, 0., b);
        turned(&mut self.m.enamel, c, [(0.42, 0.2, 0.), (0.47, 0.21, 0.), (0.48, 0., 0.)], 12, dimmed(oak(), 0.9))?;
        turned(&mut self.m.enamel, c, [(0.415, 0., 0.), (0.42, 0.2, 0.)], 12, dimmed(oak(), 0.6))?;
        for i in 0..3 {
            let out = self.on.at((i as f32 * 2.09).sin(), 0., (i as f32 * 2.09).cos());
            self.m.joist(c + out * 0.2 - Y * 0.02, c + out * 0.13 + Y * 0.44, 0.05, dimmed(oak(), 0.7))?;
        }
        self.stop([a, 0.24, b], [0.2, 0.24, 0.2]);
        Ok(())
    }

    /// Daub between the posts, on every wall but where a way goes through it. What stands at a wall
    /// stands off the daub afterwards.
    pub fn plaster(&mut self, k: &mut Works) -> EngineResult<()> {
        const DEEP_M: f32 = 0.2;
        let [l, r, d] = self.walls;
        let f = self.front();
        let shade = rgb(255, 250, 236).lerp(rgb(214, 206, 180), k.rng.f32());
        let high = BEAMS_M * 0.5 + 0.05;
        let (long, wide) = (d + f, l + r);
        for (from, to, out) in [
            ([-l, -f], [-l, d], -self.on.along),
            ([r, -f], [r, d], self.on.along),
            ([-l, d], [r, d], self.on.back),
            ([-l, -f], [r, -f], -self.on.back),
        ] {
            let run = if from[0] == to[0] { long } else { wide };
            let n = (run / 0.72).round() as usize;
            let (a, b) = (self.on.at(from[0], 0., from[1]), self.on.at(to[0], 0., to[1]));
            let side = out.cross(Y);
            for i in 0..n {
                let c = a.lerp(b, (i as f32 + 0.5) / n as f32);
                if self.room.on_a_way(c + Y * 1.2, 2.1 + run / n as f32 * 0.5) {
                    continue;
                }
                // Each a little behind or before the next, and into it.
                let half = Vec3::new(run / n as f32 * 0.5 + 0.01, high, 0.16);
                let off = 0.16 - DEEP_M + 0.009 * (i % 2) as f32;
                let tint = dimmed(shade, k.rng.range([0.9, 1.]));
                block(&mut self.m.stone, c + out * off + Y * (high - 0.1), [side, Y, -out], half, tint, SAWN, &mut k.rng)?;
            }
        }
        self.walls = self.walls.map(|w| w - DEEP_M);
        Ok(())
    }

    /// Floorboards, from the door to the back wall.
    pub fn boards(&mut self, k: &mut Works) -> EngineResult<()> {
        const TOP_M: f32 = 0.045;
        let [l, r, d] = self.walls;
        let n = ((l + r) / 0.31) as usize;
        let wide = (l + r) / n as f32;
        for i in 0..n {
            let a = -l + (i as f32 + 0.5) * wide;
            // In the middle they go on through the porch to the door.
            let from = if a.abs() < 1.7 { -self.front() - 2. } else { -self.front() };
            let cut = from + (d - from) * k.rng.range([0.3, 0.7]);
            for (b0, b1) in [(from, cut), (cut, d)] {
                let half = Vec3::new(wide * 0.5 - 0.008, 0.05, (b1 - b0) * 0.5 - 0.006);
                let y = TOP_M - 0.05 + k.rng.range([-0.006, 0.006]);
                let tint = dimmed(pale(), k.rng.range([0.5, 0.78]));
                let c = self.on.at(a, y, (b0 + b1) * 0.5);
                block(&mut self.m.enamel, c, [self.on.along, Y, -self.on.back], half, tint, SAWN, &mut k.rng)?;
            }
        }
        Ok(())
    }

    /// How far the wall with the door is from the middle.
    fn front(&self) -> f32 {
        self.room.size.z.min(self.room.size.x) - 0.1
    }

    /// Corner posts, a plate round the walls and the beams of the ceiling.
    pub fn beams(&mut self, k: &mut Works) -> EngineResult<()> {
        let [l, r, d] = self.walls;
        let front = 0.35 - self.front();
        for a in [-l + 0.14, r - 0.14] {
            for b in [front, 0.1, d - 0.14] {
                let tint = dimmed(oak(), k.rng.range([0.6, 0.9]));
                self.m.joist(self.on.at(a, -0.2, b), self.on.at(a, BEAMS_M + 0.1, b), 0.24, tint)?;
            }
            self.m.joist(self.on.at(a, BEAMS_M - 0.14, front - 0.4), self.on.at(a, BEAMS_M - 0.14, d + 0.2), 0.26, dimmed(oak(), 0.7))?;
        }
        let n = 6;
        for i in 0..n {
            let b = front + (d - 0.2 - front) * i as f32 / (n - 1) as f32;
            let tint = dimmed(oak(), k.rng.range([0.55, 0.85]));
            self.m.joist(self.on.at(-l - 0.3, BEAMS_M + 0.08, b), self.on.at(r + 0.3, BEAMS_M + 0.08, b), 0.2, tint)?;
        }
        Ok(())
    }

    pub fn done(mut self, k: &mut Works) -> EngineResult<()> {
        if self.silver.face_count() > 0 {
            finish::silver()?.apply_scaled(&mut self.silver, 0.8)?;
            self.silver.set_surface_material(SurfaceMaterial { metallic: 0.92, roughness: 0.3, ..Default::default() });
            k.show(std::mem::take(&mut self.silver), vec![self.room.place()]);
        }
        k.lay(self.m, vec![self.room.place()])
    }

    /// A bowl, open at the top.
    pub fn bowl(&mut self, a: f32, y: f32, b: f32, r: f32, tint: Color) -> EngineResult<()> {
        let c = self.on.at(a, y, b);
        turned(&mut self.m.enamel, c, [(0., r * 0.45, 0.), (r * 0.35, r * 0.9, 0.), (r * 0.6, r, 0.), (r * 0.6, r * 0.9, 0.), (r * 0.2, r * 0.4, 0.), (r * 0.18, 0., 0.)], 14, tint)
    }

    fn candle(&mut self, a: f32, y: f32, b: f32, h: f32) -> EngineResult<()> {
        let c = self.on.at(a, y, b);
        turned(&mut self.m.enamel, c, [(-0.01, 0.035, 0.), (h, 0.03, 0.), (h + 0.005, 0., 0.)], 8, wax())?;
        turned(&mut self.m.light, c + Y * h, [(0.005, 0.004, 0.), (0.03, 0.014, 0.), (0.085, 0., 0.)], 6, green())
    }

    /// A table laid for two, and the oar he did not take.
    fn ferryman(&mut self) -> EngineResult<()> {
        let mut g = Rng::new(self.seed(1));
        let b = self.walls[2] - 1.0;
        self.table([0., b], [1.0, 0.5], 0.82, oak(), &mut g)?;
        for s in BOTH {
            self.stool(s * 1.38, b)?;
            self.bowl(s * 0.62, 0.82, b, 0.15, pale())?;
            self.piece([s * 0.62, 0.83, b + 0.26], [0.1, 0.008, 0.02], pale(), &mut g)?;
        }
        jar(&mut self.m.enamel, self.on.at(0.12, 0.82, b + 0.24), 0.34, false, rgb(150, 160, 150))?;
        self.candle(-0.1, 0.82, b - 0.1, 0.2)?;
        let r = self.walls[1];
        let (a, b0) = (self.on.at(r - 0.75, 0., 1.5), self.on.at(r - 0.32, 3.3, 1.9));
        self.m.joist(a.lerp(b0, 0.25), b0, 0.075, pale())?;
        for s in BOTH {
            let off = self.on.back * (0.07 * s);
            self.m.joist(a + off, a.lerp(b0, 0.27) + off, 0.09, dimmed(pale(), 0.8))?;
        }
        let peg = self.on.at(-self.walls[0] + 0.25, 2.1, 1.7);
        self.m.joist(peg - self.on.along * 0.6, peg + self.on.along * 0.12, 0.05, oak())?;
        // His oilskin, on its peg.
        self.hang(-self.walls[0] + 0.32, 1.7, 2.11, [0.42, 1.25], rgb(118, 122, 84))?;
        self.lamp(-1.5, 1.7, pale_green(), 2.2)
    }

    /// A cloth `[wide, long]` hanging down from `y` in soft folds beside the left or right wall.
    pub fn hang(&mut self, a: f32, b: f32, y: f32, [wide, long]: [f32; 2], tint: Color) -> EngineResult<()> {
        const N: usize = 8;
        let step = wide / N as f32;
        for i in 0..N {
            let turn = if i % 2 == 0 { 0.5f32 } else { -0.5 };
            let (sin, cos) = turn.sin_cos();
            let side = self.on.back * cos + self.on.along * sin;
            let low = long * (0.96 + 0.04 * (i as f32 * 2.1).sin());
            let c = self.on.at(a, y - low * 0.5, b + (i as f32 + 0.5 - N as f32 * 0.5) * step);
            let half = Vec3::new(step * 0.5 / cos + 0.004, low * 0.5, 0.008);
            block(&mut self.m.cloth, c, [side, Y, side.cross(Y)], half, dimmed(tint, 0.84 + 0.05 * (i % 3) as f32), SAWN, &mut Rng::new(i as u64))?;
        }
        Ok(())
    }

    /// Her loom, with a cloth begun.
    fn weaver(&mut self) -> EngineResult<()> {
        let mut g = Rng::new(self.seed(2));
        let b = self.walls[2] - 0.75;
        for s in BOTH {
            for e in BOTH {
                self.piece([s * 1.2, 1.15, b + e * 0.42], [0.07, 1.15, 0.07], dimmed(oak(), 0.85), &mut g)?;
            }
            for y in [0.72, 2.2] {
                self.piece([s * 1.2, y, b], [0.06, 0.07, 0.48], oak(), &mut g)?;
            }
        }
        for (y, e) in [(2.25, 0.42), (2.25, -0.42), (0.82, -0.46), (0.4, 0.42)] {
            self.m.joist(self.on.at(-1.28, y, b + e), self.on.at(1.28, y, b + e), 0.13, pale())?;
        }
        // Warp threads, some of them broken, and the cloth on the breast beam.
        for i in 0..34 {
            let a = -1.05 + i as f32 * 2.1 / 33.;
            let end = if g.f32() < 0.2 { g.range([0.2, 0.7]) } else { 1. };
            let (hi, lo) = (self.on.at(a, 2.24, b + 0.36), self.on.at(a, 0.9, b - 0.44));
            self.m.joist(hi, hi.lerp(lo, end), 0.012, linen())?;
        }
        let (lo, hi) = (self.on.at(0., 0.9, b - 0.46), self.on.at(0., 1.22, b - 0.25));
        let up = (hi - lo).normalize();
        block(&mut self.m.cloth, (lo + hi) * 0.5, [self.on.along, up, self.on.along.cross(up)], Vec3::new(1.06, lo.distance(hi) * 0.5, 0.012), rgb(86, 116, 104), SAWN, &mut g)?;
        self.stop([0., 1.15, b], [1.28, 1.15, 0.5]);
        self.table([0., b - 1.05], [0.75, 0.17], 0.5, oak(), &mut g)?;
        // Baskets of wool.
        for (i, tint) in [rgb(132, 72, 62), rgb(182, 170, 132), rgb(70, 96, 108)].into_iter().enumerate() {
            let c = self.on.at(-self.walls[0] + 0.62, 0., -0.7 + i as f32 * 0.8);
            turned(&mut self.m.enamel, c, [(0., 0.22, 0.), (0.32, 0.3, 0.), (0.34, 0.28, 0.), (0.2, 0.24, 0.), (0.2, 0., 0.)], 14, rgb(150, 122, 82))?;
            for j in 0..4 {
                let off = self.on.at((j as f32 * 1.7).sin() * 0.12, 0.3 + 0.03 * (j % 2) as f32, (j as f32 * 1.7).cos() * 0.12);
                boss(&mut self.m.cloth, c + off, 0.12, dimmed(tint, 0.8 + 0.1 * j as f32))?;
            }
            self.stop([-self.walls[0] + 0.62, 0.2, -0.7 + i as f32 * 0.8], [0.28, 0.2, 0.28]);
        }
        self.lamp(1.8, 1.0, pale_green(), 2.2)
    }

    /// Forty eels on their hooks, and the smoke hearth under them.
    fn eel_wife(&mut self, k: &mut Works) -> EngineResult<()> {
        let mut g = Rng::new(self.seed(3));
        let d = self.walls[2];
        for row in 0..4 {
            let b = d - 0.5 - row as f32 * 0.42;
            self.m.joist(self.on.at(-self.walls[0] - 0.6, 3.35, b), self.on.at(self.walls[1] + 0.6, 3.35, b), 0.09, oak())?;
            for i in 0..10 {
                let a = -2.4 + i as f32 * 0.53 + g.range([-0.08, 0.08]);
                let long = g.range([0.7, 1.05]);
                let sway = g.range([-0.07, 0.07]);
                let top = self.on.at(a, 3.33, b);
                let c = dimmed(rgb(104, 84, 58), g.range([0.6, 1.15]));
                let bend = self.on.along * sway;
                forms::root(&mut self.m.enamel, [(top, 0.022), (top - Y * long * 0.25 + bend, 0.045), (top - Y * long * 0.7 - bend, 0.036), (top - Y * long, 0.008)], 0.1, c)?;
            }
        }
        // The hearth: a ring of stones, cold ash, a pot.
        for i in 0..9 {
            let t = i as f32 * TAU / 9.;
            let c = self.on.at(-1.7 + t.sin() * 0.55, 0.14, d - 1.0 + t.cos() * 0.55);
            block(&mut self.m.stone, c, super::hewn::axes(t.to_degrees()), Vec3::new(0.2, 0.17, 0.13), rgb(170, 168, 158), SPLIT, &mut g)?;
        }
        drift(&mut self.m.stone, self.on.at(-1.7, 0., d - 1.0), [0.42, 0.42], 0.1, 9, [rgb(92, 90, 88), rgb(130, 128, 124)])?;
        self.stop([-1.7, 0.15, d - 1.0], [0.6, 0.15, 0.6]);
        self.table([1.55, d - 0.75], [0.95, 0.42], 0.86, dimmed(oak(), 0.9), &mut g)?;
        for i in 0..3 {
            jar(&mut self.m.enamel, self.on.at(1.0 + i as f32 * 0.42, 0.86, d - 0.6), 0.36, i == 1, rgb(150, 140, 120))?;
        }
        let _ = k;
        self.lamp(1.7, 0.6, pale_green(), 2.2)
    }

    /// A bed made up and nobody in it. No lamp.
    fn midwife(&mut self) -> EngineResult<()> {
        let mut g = Rng::new(self.seed(4));
        // Clear of the panel behind it, which is a door.
        self.bed(-self.walls[0] + 0.72, 0.6, &mut g)?;
        let r = self.walls[1];
        self.table([r - 0.65, 1.6], [0.42, 0.75], 0.8, oak(), &mut g)?;
        for i in 0..3 {
            self.bowl(r - 0.65, 0.8, 1.15 + i as f32 * 0.42, 0.17, pale())?;
        }
        // Folded linen, ready.
        for i in 0..4 {
            self.piece([r - 0.65, 0.84 + i as f32 * 0.07, 2.12 - 0.02 * i as f32], [0.24, 0.032, 0.18], dimmed(linen(), 0.85 + 0.04 * i as f32), &mut g)?;
        }
        // The lamp's own cord hangs empty.
        let p = self.on.at(0.9, 2.9, 0.4);
        cord(&mut self.m.enamel, p, self.on.at(0.9, PEAT_M, 0.4), [0., 0.014], rgb(120, 104, 80))?;
        self.m.joist(p, p - Y * 0.12 + self.on.along * 0.05, 0.02, iron())?;
        self.m.lamps.push((self.on.at(0., 2.4, 1.6), rgb(150, 170, 180), 0.5, 8.));
        Ok(())
    }

    /// A bed along the left wall with its middle at `a`, `b`.
    pub fn bed(&mut self, a: f32, b: f32, g: &mut Rng) -> EngineResult<()> {
        self.piece([a, 0.34, b], [0.5, 0.05, 1.02], oak(), g)?;
        for e in BOTH {
            let h = if e > 0. { 0.55 } else { 0.38 };
            self.piece([a, h, b + e * 1.05], [0.54, h, 0.045], dimmed(oak(), 0.85), g)?;
        }
        for s in BOTH {
            self.piece([a + s * 0.52, 0.34, b], [0.035, 0.12, 1.04], dimmed(oak(), 0.8), g)?;
        }
        let axes = [self.on.along, Y, -self.on.back];
        block(&mut self.m.cloth, self.on.at(a, 0.47, b), axes, Vec3::new(0.48, 0.09, 1.), linen(), SAWN, g)?;
        block(&mut self.m.cloth, self.on.at(a, 0.53, b - 0.28), axes, Vec3::new(0.5, 0.055, 0.7), rgb(96, 112, 122), SAWN, g)?;
        block(&mut self.m.cloth, self.on.at(a, 0.62, b + 0.76), axes, Vec3::new(0.34, 0.07, 0.18), linen(), SAWN, g)?;
        self.stop([a, 0.35, b], [0.55, 0.35, 1.08]);
        Ok(())
    }

    /// The boards of a coffin with its foot at `foot`, standing along `up`, its lid to `face`.
    fn coffin(&mut self, foot: Vec3, up: Vec3, face: Vec3, long: f32, g: &mut Rng) -> EngineResult<()> {
        let side = up.cross(face);
        let tint = dimmed(pale(), g.range([0.75, 1.05]));
        // Shoulders a third of the way down.
        let shape = [(0., 0.2), (0.68, 0.34), (1., 0.2)];
        for w in shape.windows(2) {
            let ((t0, w0), (t1, w1)) = (w[0], w[1]);
            let n = 4;
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                let half = w0 + (w1 - w0) * t;
                let c = foot + up * long * (t0 + (t1 - t0) * t);
                let step = long * (t1 - t0) / n as f32 * 0.5;
                block(&mut self.m.enamel, c, [side, up, face], Vec3::new(half, step + 0.004, 0.2), dimmed(tint, 0.9 + 0.05 * (i % 2) as f32), SAWN, g)?;
            }
        }
        Ok(())
    }

    /// Coffins, finished and begun.
    fn sawyer(&mut self) -> EngineResult<()> {
        let mut g = Rng::new(self.seed(5));
        let [l, r, d] = self.walls;
        for i in 0..4 {
            let a = -1.75 + i as f32 * 0.86;
            let lean = Vec3::Y * 0.985 + self.on.back * 0.16;
            let up = lean.normalize();
            let face = self.on.along.cross(up);
            let face = if face.dot(self.on.back) > 0. { -face } else { face };
            self.coffin(self.on.at(a, 0., d - 0.72), up, face, 1.95 - 0.12 * (i % 2) as f32, &mut g)?;
        }
        self.stop([-0.45, 1., d - 0.5], [1.7, 1., 0.42]);
        // One on its trestles, and the saw horse.
        for b in [-0.4, 0.9] {
            for s in BOTH {
                self.m.joist(self.on.at(r - 0.8 + s * 0.38, -0.02, b), self.on.at(r - 0.8 + s * 0.2, 0.62, b), 0.08, oak())?;
            }
            self.m.joist(self.on.at(r - 1.2, 0.64, b), self.on.at(r - 0.4, 0.64, b), 0.1, oak())?;
        }
        self.coffin(self.on.at(r - 0.8, 0.9, -0.75), self.on.back, Y, 2.0, &mut g)?;
        self.stop([r - 0.8, 0.55, 0.25], [0.42, 0.55, 1.05]);
        // Planks stacked along the other wall, and shavings.
        for i in 0..7 {
            self.piece([-l + 0.55 + g.range([-0.05, 0.05]), 0.05 + i as f32 * 0.075, 0.5 + g.range([-0.1, 0.1])], [0.3, 0.034, 1.4], dimmed(pale(), g.range([0.75, 1.05])), &mut g)?;
        }
        self.stop([-l + 0.55, 0.28, 0.5], [0.34, 0.28, 1.45]);
        self.lamp(-0.6, 1.4, pale_green(), 2.2)
    }

    /// Sacks, a quern and flour over everything.
    fn miller(&mut self, k: &mut Works) -> EngineResult<()> {
        let mut g = Rng::new(self.seed(6));
        let [l, r, d] = self.walls;
        let flour = [rgb(214, 208, 190), rgb(240, 236, 222)];
        drift(&mut self.m.stone, self.on.at(1.2, -0.03, d - 1.1), [1.5, 1.0], 0.16, 31, flour)?;
        drift(&mut self.m.stone, self.on.at(-l + 1.0, -0.03, 0.9), [0.9, 1.3], 0.12, 32, flour)?;
        for (a, y, b) in [(-1.9, 0., 0.45), (-1.2, 0., 0.42), (-0.5, 0., 0.5), (-1.55, 0.56, 0.46), (-0.86, 0.56, 0.5)] {
            let c = self.on.at(a, y, d - b);
            let r = 0.32 * g.range([0.94, 1.06]);
            turned(&mut self.m.cloth, c, [(0., r * 0.8, 0.), (0.12, r, 0.), (0.38, r * 0.98, 0.), (0.54, r * 0.55, 0.), (0.6, r * 0.2, 0.), (0.7, r * 0.34, 0.), (0.7, 0., 0.)], 12, dimmed(rgb(206, 190, 154), g.range([0.8, 1.])))?;
        }
        self.stop([-1.2, 0.55, d - 0.47], [1.05, 0.55, 0.36]);
        // The quern.
        let c = self.on.at(r - 0.95, 0., d - 0.95);
        for (y, r) in [(0., 0.62), (0.36, 0.56)] {
            turned(&mut self.m.stone, c + Y * y, [(0., r, 0.), (0.3, r, 0.), (0.34, r * 0.94, 0.), (0.34, 0.09, 0.), (0.2, 0.08, 0.)], 24, rgb(196, 192, 182))?;
        }
        self.m.joist(c + self.on.along * 0.4 + Y * 0.66, c + self.on.along * 0.4 + Y * 1.0, 0.05, oak())?;
        self.stop([r - 0.95, 0.36, d - 0.95], [0.56, 0.36, 0.56]);
        let _ = k;
        self.lamp(-0.4, 1.3, rgb(190, 240, 190), 2.6)
    }

    /// Two hundred and seven pegs on the wall, and the last without a name.
    fn sexton(&mut self) -> EngineResult<()> {
        let mut g = Rng::new(self.seed(7));
        let d = self.walls[2];
        let (rows, cols) = (9, 23);
        self.piece([0., 1.95, d - 0.04], [2.65, 1.15, 0.05], dimmed(oak(), 0.75), &mut g)?;
        for row in 0..rows {
            for col in 0..cols {
                let (a, y) = (-2.4 + col as f32 * 4.8 / (cols - 1) as f32, 2.95 - row as f32 * 0.245);
                let from = self.on.at(a, y, d - 0.08);
                self.m.joist(from, from - self.on.back * 0.11 + Y * 0.02, 0.028, pale())?;
                if row * cols + col + 1 < rows * cols {
                    self.piece([a, y - 0.085, d - 0.102], [0.065, 0.03, 0.008], dimmed(linen(), g.range([0.85, 1.1])), &mut g)?;
                }
            }
        }
        self.stop([0., 1.5, d - 0.15], [2.65, 1.5, 0.15]);
        // Spades, and a bench.
        let l = self.walls[0];
        for i in 0..3 {
            let (lo, hi) = (self.on.at(-l + 0.6, 0.26, 0.2 + i as f32 * 0.5), self.on.at(-l - 0.12, 1.75, 0.25 + i as f32 * 0.5));
            self.m.joist(lo, hi, 0.05, oak())?;
            let up = (hi - lo).normalize();
            let (c, face) = (lo - up * 0.12, up.cross(self.on.back));
            block(&mut self.m.bronze, c, [self.on.back, up, face], Vec3::new(0.13, 0.19, 0.012), iron(), SAWN, &mut g)?;
        }
        self.table([self.walls[1] - 0.6, 0.6], [0.24, 0.9], 0.46, oak(), &mut g)?;
        self.lamp(1.2, 1.2, pale_green(), 2.2)
    }

    /// Books in rows on a shelf: `y` the board they stand on.
    pub fn books(&mut self, a: [f32; 2], y: f32, b: f32, g: &mut Rng) -> EngineResult<()> {
        const COVERS: [[u8; 3]; 4] = [[104, 62, 48], [74, 82, 62], [92, 84, 70], [58, 62, 78]];
        let mut x = a[0];
        while x < a[1] {
            let (w, h) = (g.range([0.028, 0.055]), g.range([0.15, 0.21]));
            if g.f32() < 0.88 {
                let [r, gr, bl] = COVERS[(g.f32() * 3.99) as usize];
                self.piece([x + w, y + h + 0.03, b], [w * 0.94, h, 0.14], rgb(r, gr, bl), g)?;
            }
            x += w * 2.;
        }
        Ok(())
    }

    /// The clerk's desk, his books, and his pens.
    fn scribe(&mut self, k: &mut Works) -> EngineResult<()> {
        let mut g = Rng::new(self.seed(8));
        let b = self.shelves(-1.1, 1.3, 0.35, 5, &mut g)?;
        for i in 0..5 {
            self.books([-2.32, 0.1], 0.35 + i as f32 * 0.55, b, &mut g)?;
        }
        let d = self.walls[2];
        self.table([1.6, d - 0.85], [0.85, 0.45], 0.95, oak(), &mut g)?;
        // An open book, all its lines ruled and none written.
        let c = self.on.at(1.55, 1., d - 0.9);
        for s in BOTH {
            let axes = [self.on.along - Y * s * 0.12, Y + self.on.along * s * 0.12, -self.on.back].map(Vec3::normalize);
            block(&mut self.m.cloth, c + self.on.along * s * 0.19, axes, Vec3::new(0.18, 0.022, 0.25), wax(), SAWN, &mut g)?;
        }
        for i in 0..26 {
            let c = self.on.at(2.2, 0.95, d - 0.66);
            let t = i as f32 * 2.4;
            let lean = Vec3::new(t.sin(), 0., t.cos()) * 0.07 * (i as f32 / 26.).sqrt();
            self.m.joist(c + lean * 0.4, c + lean * 2. + Y * g.range([0.3, 0.42]), 0.014, linen())?;
        }
        turned(&mut self.m.bronze, self.on.at(2.2, 0.95, d - 0.66), [(-0.01, 0.07, 0.), (0.16, 0.09, 0.), (0.16, 0.08, 0.), (0.1, 0., 0.)], 10, iron())?;
        self.stool(1.55, d - 1.75)?;
        self.candle(0.95, 0.95, d - 0.62, 0.16)?;
        let _ = k;
        self.lamp(0.4, 1.2, pale_green(), 2.2)
    }

    /// The bell rope that comes down through her ceiling.
    fn widow(&mut self) -> EngineResult<()> {
        let mut g = Rng::new(self.seed(9));
        let d = self.walls[2];
        let foot = self.on.at(0., 0.42, d - 1.1);
        rope(&mut self.m.enamel, foot, self.on.at(0., PEAT_M, d - 1.1), 0., 0.035)?;
        // Its woollen grip, and the rest of it put away.
        turned(&mut self.m.cloth, foot + Y * 0.75, [(0., 0.04, 0.), (0.06, 0.075, 0.), (0.55, 0.075, 0.), (0.62, 0.04, 0.)], 10, rgb(150, 64, 56))?;
        for i in 0..5 {
            forms::hoop(&mut self.m.enamel, self.on.at(0., 0.05 + i as f32 * 0.07, d - 1.1), X, Z, 0.34 - 0.03 * (i % 2) as f32, 0.07, rgb(176, 146, 100))?;
        }
        rope(&mut self.m.enamel, foot, self.on.at(0.3, 0.34, d - 1.1), 0.05, 0.033)?;
        self.stop([0., 0.2, d - 1.1], [0.36, 0.2, 0.36]);
        self.stool(-0.95, d - 1.2)?;
        self.bed(-self.walls[0] + 0.72, 0.2, &mut g)?;
        self.table([self.walls[1] - 0.65, d - 1.2], [0.4, 0.7], 0.8, oak(), &mut g)?;
        let a = self.walls[1] - 0.65;
        self.candle(a, 0.8, d - 1.5, 0.22)?;
        self.candle(a + 0.12, 0.8, d - 1.32, 0.13)?;
        self.bowl(a, 0.8, d - 0.85, 0.16, pale())?;
        self.lamp(1.1, 0.9, pale_green(), 2.2)
    }

    /// A cradle on its rockers, and the lamp that was missing from the street.
    fn cradle_room(&mut self) -> EngineResult<()> {
        let mut g = Rng::new(self.seed(10));
        let (a, b) = (0., 1.2);
        for e in BOTH {
            // Rockers, then the ends.
            for i in 0..4 {
                let t = |i: usize| i as f32 / 4. * 2. - 1.;
                let p = |t: f32| self.on.at(a + t * 0.42, 0.06 + 0.1 * t * t, b + e * 0.36);
                let (from, to) = (p(t(i)), p(t(i + 1)));
                self.m.joist(from, to, 0.07, oak())?;
            }
            self.piece([a, 0.42, b + e * 0.44], [0.31, 0.3, 0.025], pale(), &mut g)?;
        }
        for s in BOTH {
            self.piece([a + s * 0.3, 0.38, b], [0.022, 0.21, 0.44], pale(), &mut g)?;
        }
        self.piece([a, 0.2, b], [0.29, 0.02, 0.43], oak(), &mut g)?;
        let axes = [self.on.along, Y, -self.on.back];
        block(&mut self.m.cloth, self.on.at(a, 0.33, b), axes, Vec3::new(0.27, 0.11, 0.41), rgb(232, 224, 200), SAWN, &mut g)?;
        block(&mut self.m.cloth, self.on.at(a, 0.42, b - 0.12), axes, Vec3::new(0.28, 0.05, 0.28), rgb(176, 84, 62), SAWN, &mut g)?;
        self.stop([a, 0.36, b], [0.42, 0.36, 0.48]);
        self.stool(1.0, 1.3)?;
        // A rug, and a line of small things to dry.
        for i in 0..9 {
            let tint = if i % 3 == 1 { rgb(150, 72, 58) } else { rgb(196, 176, 130) };
            let c = self.on.at(-1.05 + i as f32 * 0.26, 0.062, 0.1);
            block(&mut self.m.cloth, c, [self.on.along, Y, -self.on.back], Vec3::new(0.13, 0.012, 0.62), tint, SAWN, &mut g)?;
        }
        let r = self.walls[1] - 0.3;
        let line = [self.on.at(r, 2.35, -self.front() - 0.1), self.on.at(r, 2.35, self.walls[2] + 0.1)];
        rope(&mut self.m.enamel, line[0], line[1], 0., 0.012)?;
        for i in 0..4 {
            self.hang(r, -0.7 + i as f32 * 0.62, 2.36, [0.34, 0.42], dimmed(linen(), 1.05))?;
        }
        self.lamp(-0.7, 0.4, amber(), 3.2)
    }

    /// What nobody told the reeve: eel pots, barrels and a bench to count at.
    fn eel_cellar(&mut self, k: &mut Works) -> EngineResult<()> {
        let mut g = Rng::new(self.seed(11));
        let [l, r, _] = self.walls;
        for (i, b) in [-2.6, -1.6, -0.6, 0.4].into_iter().enumerate() {
            let c = self.on.at(r - 0.75, 0., b);
            let tint = dimmed(oak(), 0.75 + 0.08 * (i % 3) as f32);
            turned(&mut self.m.enamel, c, [(0., 0.36, 0.), (0.25, 0.44, 0.), (0.5, 0.46, 0.), (0.75, 0.44, 0.), (1., 0.36, 0.), (0.95, 0.34, 0.), (0.95, 0., 0.)], 18, tint)?;
            for y in [0.14, 0.34, 0.66, 0.86] {
                forms::hoop(&mut self.m.bronze, c + Y * y, X, Z, 0.405 + 0.05 * (1. - (y - 0.5).abs() * 2.), 0.045, iron())?;
            }
            self.stop([r - 0.75, 0.5, b], [0.42, 0.5, 0.42]);
        }
        // Eel pots of withies: long baskets with a throat.
        for (i, b) in [-2.4, -1.5, -0.6].into_iter().enumerate() {
            let (from, along) = (self.on.at(-l + 0.5, 0.26, b), self.on.along);
            for ring in 0..7 {
                let t = ring as f32 / 6.;
                let rad = 0.25 * (1. - 0.6 * (t - 0.3).max(0.));
                forms::hoop(&mut self.m.enamel, from + along * t * 1.2, Y, self.on.back, rad, 0.026, dimmed(rgb(160, 128, 80), 0.8 + 0.1 * (i % 2) as f32))?;
            }
            for j in 0..12 {
                let out = Y * (j as f32 * TAU / 12.).sin() + self.on.back * (j as f32 * TAU / 12.).cos();
                self.m.joist(from + out * 0.25, from + along * 0.4 + out * 0.24, 0.018, rgb(150, 118, 74))?;
                self.m.joist(from + along * 0.4 + out * 0.24, from + along * 1.2 + out * 0.15, 0.018, rgb(150, 118, 74))?;
            }
            self.stop([-l + 1.1, 0.25, b], [0.62, 0.25, 0.26]);
        }
        self.table([-l + 0.8, 1.4], [0.5, 1.1], 0.85, dimmed(oak(), 0.9), &mut g)?;
        self.candle(-l + 0.7, 0.85, 1.0, 0.18)?;
        self.candle(-l + 0.6, 0.85, 1.9, 0.1)?;
        let _ = k;
        self.m.lamps.push((self.on.at(-l + 1.5, 1.7, 1.4), green(), 2.2, 9.));
        self.m.lamps.push((self.on.at(r - 1.7, 2.0, -1.4), rgb(170, 220, 170), 1.2, 8.));
        Ok(())
    }

    /// The village's silver, in rows, polished.
    fn strong_room(&mut self) -> EngineResult<()> {
        let mut g = Rng::new(self.seed(12));
        let b = self.shelves(0., 2.1, 0.45, 4, &mut g)?;
        for row in 0..4 {
            let y = 0.48 + row as f32 * 0.55;
            for i in 0..8 {
                let c = self.on.at(-1.8 + i as f32 * 0.51 + g.range([-0.05, 0.05]), y, b);
                let m = &mut self.silver;
                match (row + i) % 4 {
                    // A cup, a plate on its edge, a candlestick, a jug.
                    0 => turned(m, c, [(0., 0.08, 0.), (0.02, 0.07, 0.), (0.04, 0.02, 0.), (0.13, 0.02, 0.), (0.18, 0.08, 0.), (0.3, 0.095, 0.), (0.3, 0.085, 0.), (0.2, 0., 0.)], 14, silver())?,
                    1 => forms::hoop(m, c + Y * 0.138, self.on.along, Y, 0.12, 0.05, silver())?,
                    2 => turned(m, c, [(0., 0.1, 0.), (0.03, 0.09, 0.), (0.05, 0.025, 0.), (0.12, 0.035, 0.), (0.16, 0.02, 0.), (0.3, 0.024, 0.), (0.32, 0.055, 0.), (0.34, 0.055, 0.), (0.34, 0., 0.)], 14, silver())?,
                    _ => jar(m, c, 0.32, false, silver())?,
                }
            }
        }
        self.table([self.walls[1] - 0.6, 0.2], [0.36, 0.8], 0.82, oak(), &mut g)?;
        self.candle(self.walls[1] - 0.6, 0.82, 0.6, 0.2)?;
        self.m.lamps.push((self.on.at(0.3, 2.6, 0.6), rgb(210, 240, 214), 2.6, 8.));
        Ok(())
    }

    pub fn seed(&self, n: u64) -> u64 {
        self.room.warren().file().seed ^ n.wrapping_mul(7919)
    }
}
