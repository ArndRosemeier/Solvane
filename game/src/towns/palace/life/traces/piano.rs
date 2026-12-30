//! A cottage piano of walnut and glass in Yesterday's Suite. It plays when
//! nobody is in the room. Its keys go down by themselves, and stop.
use super::super::kitchen::make::{bar, gilt, metal, walnut};
use super::*;

/// In the suite's own metres, against its south windows; it looks north.
const AT: Vec3 = Vec3::new(0.3, 0., 12.3);
const STOOL: Vec3 = Vec3::new(0.45, 0., 11.15);
const WIDE: f32 = 1.5;
const DEEP: f32 = 0.6;
const HIGH: f32 = 1.34;
const KEYS_HIGH: f32 = 0.76;
const WHITES: usize = 29;
const KEY: f32 = 0.0425;
/// From the piano's middle to the back of its keys, and how long they are.
const KEYS_BACK: f32 = 0.27;
const KEY_LONG: f32 = 0.17;

const BEAT_S: f32 = 0.6;
/// The tune and the silence after it (s).
const ROUND_S: f64 = 31.;
const HEARD_M: f32 = 60.;

/// The keys that play, by their sound and their place: white ones from C3 on;
/// `true`, the black one after it.
const NOTES: [(&str, usize, bool); 11] = [
    ("ada_f3", 3, false), ("ada_a3", 5, false), ("ada_c4", 7, false), ("ada_f4", 10, false), ("ada_g4", 11, false), ("ada_a4", 12, false),
    ("ada_bb4", 12, true), ("ada_c5", 14, false), ("ada_d5", 15, false), ("ada_e5", 16, false), ("ada_f5", 17, false),
];
/// The tune in three-four time: when (beats) and which of [`NOTES`]. It stops on the
/// chord that wants to go home.
const TUNE: [(f32, usize); 20] = [
    (0., 0), (0., 5), (1., 7), (2., 10), (3., 1), (3., 9), (4.5, 8), (5., 7), (6., 0), (6., 5), (7., 2),
    (9., 2), (9., 6), (10., 8), (11., 7), (12., 0), (12., 5), (14., 4), (15., 2), (15., 4),
];
/// Home: only once Theodric has sat down.
const HOME: [(f32, usize); 4] = [(18., 0), (18., 1), (18., 2), (18., 3)];

pub(super) struct Piano {
    cast: Cast,
    at: Vec3,
    room: (Vec3, Vec3),
    keys: Vec<usize>,
    pressed: [f32; NOTES.len()],
    stool: usize,
    /// How far the stool has turned, and how fast it still does (deg/s).
    spin: (f32, f32),
    last: Option<f64>,
    solids: Option<engine::solids::SolidsId>,
    candles: Vec<Candle>,
}

/// What is struck between `from` and `to`, seconds into a round.
fn struck(from: f32, to: f32, home: bool) -> impl Iterator<Item = usize> {
    TUNE.into_iter().chain(HOME.into_iter().filter(move |_| home)).filter(move |(b, _)| (from..to).contains(&(0.5 + b * BEAT_S))).map(|(_, k)| k)
}

impl Piano {
    pub fn all(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.cast.all()
    }

    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let deck = &house.decks["suite"];
        let suite = house.origin + deck.center;
        let at = suite + AT;
        let mut cast = Cast::default();
        let round = |p: Vec3| place(at + p).with_yaw_deg(180.);
        cast.add(case()?, round(Vec3::ZERO));
        cast.add(works()?, round(Vec3::ZERO));
        cast.add(pane()?, round(Vec3::ZERO));
        cast.add(still_keys()?, round(Vec3::ZERO));
        cast.add(sheet()?, round(Vec3::ZERO));
        let shelf = Y * HIGH;
        let candles = [-0.6, 0.6].map(|x| Candle::new(&mut cast, "candlestick", at + shelf + X * x, 1.));
        let candles = candles.into_iter().collect::<EngineResult<_>>()?;
        let vase = prop("vase")?;
        cast.add(vase, place(at + shelf + X * 0.22 + Z * 0.05).with_scale(1.3));
        let keys = NOTES
            .iter()
            .map(|&(_, _, black)| {
                let mut m = Mesh::new();
                key(&mut m, 0., black)?;
                Ok(cast.add(ivory(m), round(Vec3::ZERO)))
            })
            .collect::<EngineResult<_>>()?;
        let stool = cast.add(stool()?, place(suite + STOOL));
        Ok(Self {
            cast,
            at,
            room: (suite - deck.half - Y * 2., suite + deck.half + Y * 7.),
            keys,
            pressed: [0.; NOTES.len()],
            stool,
            spin: (20., 0.),
            last: None,
            solids: None,
            candles,
        })
    }

    pub fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        if self.solids.is_none() {
            let half = Vec3::new(WIDE, HIGH, DEEP + 0.24) * 0.5;
            let case = engine::solids::Solid::cuboid(self.at + Y * half.y - Z * 0.12, half, 0.);
            let stool = engine::solids::Solid::cuboid(self.at + (STOOL - AT) + Y * 0.27, Vec3::new(0.18, 0.27, 0.18), 0.);
            self.solids = Some(world.add_solids(vec![case, stool])?);
        }
        self.cast.enter(world, 3)
    }

    pub fn leave(&mut self, world: &mut World) {
        self.cast.leave(world);
        self.candles.iter_mut().for_each(|c| c.leave(world));
        if let Some(id) = self.solids.take() {
            world.remove_solids(id);
        }
    }

    pub fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        self.candles.iter_mut().try_for_each(|c| c.step(world, see))?;
        if see.eye.distance_squared(self.at) > HEARD_M * HEARD_M {
            self.last = None;
            return Ok(());
        }
        let home = see.who.done(FINALE);
        let company = see.who.feet.is_some_and(|p| p.cmpgt(self.room.0).all() && p.cmplt(self.room.1).all());
        let now = see.now.seconds;
        let into = now.rem_euclid(ROUND_S) as f32;
        let mut hit = [false; NOTES.len()];
        if let Some(last) = self.last.replace(now) {
            let was = last.rem_euclid(ROUND_S) as f32;
            if now - last < 0.5 && into > was {
                if company && !home {
                    // Somebody has just got up from it: the stool still turns.
                    if self.spin.1 < 0. {
                        self.spin.1 = 130.;
                    }
                } else {
                    for k in struck(was, into, home) {
                        hit[k] = true;
                        see.heard.push((NOTES[k].0, self.at + Y));
                    }
                }
            }
        }
        // While the tune is on, whoever comes in sets the stool going.
        let playing = into < 0.5 + 16. * BEAT_S;
        if !company || home {
            self.spin.1 = if playing && !home { -1. } else { 0. };
        } else if self.spin.1 > 0. {
            self.spin.0 = (self.spin.0 + self.spin.1 * see.dt).rem_euclid(360.);
            self.spin.1 = (self.spin.1 - 26. * see.dt).max(0.);
        }
        self.cast.put(world, self.stool, place(self.at + (STOOL - AT)).with_yaw_deg(self.spin.0))?;
        for (k, &(_, i, black)) in NOTES.iter().enumerate() {
            // Down at once, up by and by.
            let to = if hit[k] { 1. } else { (self.pressed[k] - see.dt / 0.55).max(0.) };
            self.pressed[k] = to;
            self.lay_key(world, k, i, black, ease(to))?;
        }
        Ok(())
    }

    fn lay_key(&self, world: &mut World, k: usize, i: usize, black: bool, down: f32) -> EngineResult<()> {
        // The piano is turned half round: its +X lies to the west.
        let p = self.at + Vec3::new(-key_x(i, black), KEYS_HIGH, -KEYS_BACK);
        self.cast.put(world, self.keys[k], place(p).with_yaw_deg(180.).with_pitch_deg(6.5 * down))
    }
}

/// Where the middle of a key is, from the piano's own middle. Whoever sits
/// before it looks along its -Z and has its +X to the right: the high notes.
fn key_x(i: usize, black: bool) -> f32 {
    ((i as f32 - (WHITES - 1) as f32 * 0.5) + if black { 0.5 } else { 0. }) * KEY
}

/// A key whose back end lies in the origin, pointing along +Z.
fn key(m: &mut Mesh, x: f32, black: bool) -> EngineResult<()> {
    if black {
        m.add_box(Vec3::new(x, 0.012, KEY_LONG * 0.31), Vec3::new(KEY * 0.52, 0.026, KEY_LONG * 0.62), rgb(34, 30, 34))?;
        return Ok(());
    }
    m.add_box(Vec3::new(x, -0.011, KEY_LONG * 0.5), Vec3::new(KEY - 0.0025, 0.022, KEY_LONG), rgb(238, 230, 210))
}

fn ivory(mut m: Mesh) -> PreparedMesh {
    m.set_surface_material(SurfaceMaterial { roughness: 0.3, ..Default::default() });
    m.prepare()
}

fn still_keys() -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let plays = |i: usize, black: bool| NOTES.iter().any(|&(_, k, b)| k == i && b == black);
    for i in 0..WHITES {
        if !plays(i, false) {
            key(&mut m, key_x(i, false), false)?;
        }
        // C D E F G A B: no black one after E and B.
        if !matches!(i % 7, 2 | 6) && i + 1 < WHITES && !plays(i, true) {
            key(&mut m, key_x(i, true), true)?;
        }
    }
    let mut out = Mesh::new();
    out.append_translated(&m, Vec3::new(0., KEYS_HIGH, KEYS_BACK))?;
    Ok(ivory(out))
}

/// Everything of wood; the piano looks along +Z.
fn case() -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let (w, d) = (WIDE * 0.5, DEEP * 0.5);
    let pale = rgb(168, 112, 74);
    for s in [-1., 1.] {
        m.add_box(Vec3::new(s * (w - 0.03), HIGH * 0.5, 0.), Vec3::new(0.06, HIGH - 0.02, DEEP), walnut())?;
        // The cheeks beside the keys, and the legs under them.
        m.add_box(Vec3::new(s * (w - 0.045), KEYS_HIGH + 0.005, d + 0.1), Vec3::new(0.085, 0.13, 0.22), walnut())?;
        let leg = [(0., 0.), (0.045, 0.), (0.055, 0.04), (0.03, 0.09), (0.036, 0.3), (0.058, 0.52), (0.04, 0.58), (0.06, 0.62), (0.06, 0.66), (0., 0.66)];
        turned(&mut m, Vec3::new(s * (w - 0.075), 0.02, d + 0.13), &leg, 14, walnut())?;
    }
    m.add_box(Vec3::new(0., KEYS_HIGH - 0.075, d + 0.09), Vec3::new(WIDE - 0.02, 0.07, 0.26), walnut())?;
    m.add_box(Vec3::new(0., KEYS_HIGH - 0.032, d + 0.198), Vec3::new(WIDE - 0.18, 0.03, 0.03), pale)?;
    m.add_box(Vec3::new(0., 0.04, 0.02), Vec3::new(WIDE + 0.03, 0.08, DEEP + 0.05), walnut())?;
    m.add_box(Vec3::new(0., HIGH - 0.02, 0.), Vec3::new(WIDE + 0.07, 0.045, DEEP + 0.07), walnut())?;
    m.add_box(Vec3::new(0., HIGH * 0.5, -d + 0.02), Vec3::new(WIDE - 0.12, HIGH - 0.06, 0.03), rgb(92, 58, 40))?;
    // Below the keys a panel with a raised field; above them a frame for the glass.
    m.add_box(Vec3::new(0., 0.36, d - 0.05), Vec3::new(WIDE - 0.11, 0.6, 0.04), walnut())?;
    m.add_box(Vec3::new(0., 0.36, d - 0.03), Vec3::new(WIDE - 0.4, 0.4, 0.03), pale)?;
    m.add_box(Vec3::new(0., KEYS_HIGH + 0.05, d - 0.04), Vec3::new(WIDE - 0.11, 0.055, 0.05), walnut())?;
    m.add_box(Vec3::new(0., HIGH - 0.075, d - 0.04), Vec3::new(WIDE - 0.11, 0.07, 0.05), walnut())?;
    // The desk for the notes.
    m.add_box(Vec3::new(0., KEYS_HIGH + 0.105, d + 0.02), Vec3::new(0.62, 0.02, 0.1), pale)?;
    m.add_box(Vec3::new(0., KEYS_HIGH + 0.125, d + 0.068), Vec3::new(0.62, 0.03, 0.012), pale)?;
    wood(m)
}

/// What is of brass: the harp behind the glass with its strings, hinges, pedals.
fn works() -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let d = DEEP * 0.5;
    let (low, high) = (0.12, HIGH - 0.08);
    let z = 0.02;
    bar(&mut m, Vec3::new(-0.66, high - 0.03, z), Vec3::new(0.66, high - 0.13, z), 0.022, gilt())?;
    for i in 0..40 {
        let x = -0.64 + 1.28 * i as f32 / 39.;
        let top = high - 0.08 - 0.1 * (x / 1.32);
        bar(&mut m, Vec3::new(x, low, z - 0.02), Vec3::new(x * 0.98, top, z - 0.02), 0.0028, rgb(238, 208, 140))?;
        // The hammers wait in a row before the strings.
        bar(&mut m, Vec3::new(x, KEYS_HIGH + 0.1, z + 0.1), Vec3::new(x, KEYS_HIGH + 0.24, z + 0.05), 0.004, gilt())?;
        m.add_box(Vec3::new(x, KEYS_HIGH + 0.25, z + 0.035), Vec3::new(0.018, 0.026, 0.05), rgb(222, 198, 176))?;
    }
    for x in [-0.44, 0.02, 0.46] {
        bar(&mut m, Vec3::new(x, low, z + 0.004), Vec3::new(x + 0.05, high - 0.07 - 0.1 * (x / 1.32), z + 0.004), 0.014, gilt())?;
    }
    for x in [-0.09, 0.09] {
        bar(&mut m, Vec3::new(x, 0.075, d - 0.08), Vec3::new(x, 0.06, d + 0.12), 0.017, gilt())?;
    }
    metal(m)
}

/// The glass over the hammers.
fn pane() -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let tint = Color { a: 0.22, ..rgb(170, 214, 214) };
    m.add_box(Vec3::new(0., (KEYS_HIGH + HIGH) * 0.5 - 0.02, DEEP * 0.5 - 0.04), Vec3::new(WIDE - 0.12, HIGH - KEYS_HIGH - 0.17, 0.012), tint)?;
    m.set_surface_material(SurfaceMaterial { roughness: 0.08, ..Default::default() });
    Ok(m.prepare())
}

/// A sheet of music on the desk, leaning back.
fn sheet() -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let paper = rgb(238, 228, 202);
    let ink = rgb(70, 58, 56);
    for s in [-1., 1.] {
        m.add_box(Vec3::new(s * 0.112, 0.15, 0.), Vec3::new(0.22, 0.3, 0.004), paper)?;
        for staff in 0..4 {
            for l in 0..5 {
                m.add_box(Vec3::new(s * 0.112, 0.26 - 0.062 * staff as f32 - 0.0062 * l as f32, 0.0028), Vec3::new(0.19, 0.0012, 0.0016), ink)?;
            }
            // Half of the right hand page was never written.
            for n in 0..if s > 0. || staff < 2 { 7 } else { 0 } {
                let y = 0.249 - 0.062 * staff as f32 + 0.012 * ((n * 5 + staff * 3) % 4) as f32 - 0.012;
                m.add_box(Vec3::new(s * 0.112 - 0.08 + 0.026 * n as f32, y, 0.0034), Vec3::new(0.0075, 0.0055, 0.0016), ink)?;
            }
        }
    }
    let mut lean = Mesh::new();
    make::lay(&mut lean, &m, Quat::from_rotation_x(-0.2), Vec3::new(0., KEYS_HIGH + 0.117, DEEP * 0.5 + 0.045))?;
    Ok(make::matt(lean, 0.9))
}

fn stool() -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    turned(&mut m, Vec3::ZERO, &[(0., 0.16), (0.05, 0.16), (0.036, 0.24), (0.05, 0.36), (0.03, 0.42), (0.03, 0.47), (0.06, 0.475), (0., 0.476)], 14, walnut())?;
    turned(&mut m, Vec3::ZERO, &[(0., 0.47), (0.17, 0.47), (0.185, 0.485), (0.185, 0.505), (0.17, 0.515), (0., 0.515)], 28, walnut())?;
    turned(&mut m, Vec3::ZERO, &[(0.168, 0.512), (0.175, 0.535), (0.14, 0.562), (0., 0.572)], 28, rgb(138, 46, 62))?;
    for k in 0..3 {
        let out = Quat::from_rotation_y(TAU * k as f32 / 3. + 0.4) * X;
        crate::towns::canopy::carving::rib(&mut m, &[(Y * 0.25 + out * 0.02, 0.022), (Y * 0.2 + out * 0.13, 0.022), (Y * 0.05 + out * 0.2, 0.017), (Y * 0.012 + out * 0.235, 0.024)], walnut())?;
    }
    // A fringe of brass nails, so that one sees it turn.
    for k in 0..9 {
        let p = Quat::from_rotation_y(TAU * k as f32 / 9.) * X * 0.185 + Y * 0.495;
        m.append_translated(&Mesh::ball(p, 0.009, gilt())?, Vec3::ZERO)?;
    }
    wood(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tune_breaks_off_until_theodric_has_supper() {
        let whole = |home| {
            let step = 1. / 60.;
            (0..(ROUND_S as f32 / step) as usize).flat_map(|i| struck(i as f32 * step, (i + 1) as f32 * step, home)).collect::<Vec<_>>()
        };
        assert_eq!(whole(false).len(), TUNE.len());
        let home = whole(true);
        assert_eq!(home.len(), TUNE.len() + HOME.len());
        assert_eq!(NOTES[home[home.len() - 1]].0, "ada_f4", "it ends where it is at home");
        assert!(f64::from(0.5 + 18. * BEAT_S) < ROUND_S - 5.);
    }

    #[test]
    #[ignore = "slow: paints the grain of its wood and metal first"]
    fn every_part_of_the_piano_looks_outwards() {
        for (name, m) in [("case", case()), ("works", works()), ("pane", pane()), ("keys", still_keys()), ("sheet", sheet()), ("stool", stool())] {
            assert!(engine::inside_out::find(m.unwrap().built()).is_empty(), "{name}");
        }
    }

    /// Every key that plays has its own sound in the book.
    #[test]
    fn the_keys_lie_from_left_to_right_and_name_real_sounds() {
        let book = std::fs::read_to_string(solvane_base::repo::data().join("sounds.json")).unwrap();
        for (name, ..) in NOTES {
            assert!(book.contains(&format!("\"{name}\": \"cook/piano")), "{name}");
        }
        // Its middle is before the keys: right of who looks along -Z is +X.
        let right = Vec3::NEG_Z.cross(Y).x;
        assert!(key_x(28, false) * right > 0. && key_x(0, false) * right < 0.);
        assert!(key_x(12, true) > key_x(12, false) && key_x(12, true) < key_x(13, false));
    }
}
