//! Ada was here a moment ago. She is never seen: bare feet in spilled flour,
//! a cup that still steams beside a chair drawn back, a page that turns, a
//! piano in the next room that breaks off as one comes in. Once Theodric has
//! sat down to his supper she has no more to wait for: the feet and the steam
//! stay away, and the piano plays its tune to the end.
use super::kitchen::make::{self, turned, wood};
use super::kitchen::{candle::Candle, steam, Plume};
use super::*;
use solvane_base::ease::ease;
use std::f32::consts::TAU;

mod piano;

/// The flour on its landing, in the landing's own metres.
const SPILL: Vec3 = Vec3::new(-1.3, 0.004, -1.0);
const SPILL_SIZE: Vec2 = Vec2::new(2.3, 1.75);
/// Where she walks: across the flour, a stop on tiptoe, and on to the south.
const WALK: [Vec3; 5] = [
    Vec3::new(-3.0, 0., -1.9),
    Vec3::new(-1.6, 0., -1.75),
    Vec3::new(-0.2, 0., -0.9),
    Vec3::new(0.35, 0., 0.6),
    Vec3::new(0.3, 0., 3.4),
];
const STRIDE_M: f32 = 0.52;
/// The round of the footprints, and what each of them takes (s).
const WALK_S: f64 = 38.;
const STEP_S: f32 = 0.72;
const STAY_S: f32 = 13.;
const FADE_S: f32 = 5.;

/// The table for two in the library, in the library's own metres.
const NOOK: Vec3 = Vec3::new(7.4, 0., 8.4);
const TABLE_HIGH: f32 = 0.78;
const PAGE_S: f64 = 16.;

const REACH_M: f32 = 40.;

fn place(p: Vec3) -> Place {
    Place::new(p.x, p.y, p.z)
}

/// A footprint: where, which way, when, and whether it lies in the flour.
struct Print {
    entity: usize,
    at: Vec3,
    yaw: f32,
    /// Seconds into the round.
    when: f32,
}

pub(super) struct Traces {
    cast: Cast,
    flour: Vec3,
    prints: Vec<Print>,
    walked: Option<f64>,
    nook: Vec3,
    candle: Candle,
    chair: usize,
    leaf: usize,
    /// How far the page is over, and whether it is on its way.
    turned: f32,
    paged: Option<f64>,
    steam: Plume,
    boxes: Vec<engine::solids::Solid>,
    solids: Option<engine::solids::SolidsId>,
    piano: piano::Piano,
}

/// Along `WALK`, `s` metres from its start: the place and the heading.
fn along(s: f32) -> (Vec3, Vec3) {
    let mut left = s;
    for pair in WALK.windows(2) {
        let d = pair[1] - pair[0];
        if left <= d.length() {
            return (pair[0] + d.normalize() * left, d.normalize());
        }
        left -= d.length();
    }
    (WALK[4], (WALK[4] - WALK[3]).normalize())
}

/// How much of a print is seen `t` seconds after its foot came down.
fn seen(t: f32) -> f32 {
    ease((t / 0.25).clamp(0., 1.)) * (1. - ease(((t - STAY_S) / FADE_S).clamp(0., 1.)))
}

/// The sole of a bare foot and its toes, flat, looking along +Z; `s` is its
/// side (1 the right one). On tiptoe only the ball and the toes touch.
fn sole(s: f32, tiptoe: bool, tone: Color) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    // Half widths and middles from heel to ball.
    let rows: [(f32, f32, f32); 9] = [
        (-0.125, 0.012, 0.), (-0.115, 0.026, 0.), (-0.09, 0.033, 0.), (-0.05, 0.026, 0.006), (-0.01, 0.022, 0.012),
        (0.03, 0.033, 0.006), (0.06, 0.043, 0.), (0.082, 0.04, -0.003), (0.094, 0.02, -0.006),
    ];
    let rows = &rows[if tiptoe { 5 } else { 0 }..];
    let mut ring = vec![];
    for &(z, w, mid) in rows {
        ring.push(Vec3::new(s * mid + w, 0., z));
    }
    for &(z, w, mid) in rows.iter().rev() {
        ring.push(Vec3::new(s * mid - w, 0., z));
    }
    let flat = |m: &mut Mesh, ring: &[Vec3]| -> EngineResult<()> {
        let c = ring.iter().sum::<Vec3>() / ring.len() as f32;
        let mut ids = vec![];
        for p in std::iter::once(&c).chain(ring) {
            let id = m.add_point(*p)?;
            m.set_point_color(id, tone)?;
            ids.push(id);
        }
        for k in 0..ring.len() {
            m.add_triangle(ids[0], ids[1 + (k + 1) % ring.len()], ids[1 + k])?;
        }
        Ok(())
    };
    flat(&mut m, &ring)?;
    for (i, (x, z, r)) in [(-0.028, 0.122, 0.0145), (-0.004, 0.126, 0.0095), (0.014, 0.12, 0.0085), (0.029, 0.11, 0.008), (0.041, 0.096, 0.0072)].into_iter().enumerate() {
        let toe: Vec<_> = (0..10)
            .map(|k| {
                let (sin, cos) = (TAU * k as f32 / 10.).sin_cos();
                Vec3::new(s * x + cos * r, 0., z + sin * r * if i == 0 { 1.15 } else { 1.05 })
            })
            .collect();
        flat(&mut m, &toe)?;
    }
    m.set_surface_material(SurfaceMaterial { roughness: 0.95, ..Default::default() });
    Ok(m)
}

impl Traces {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let mut cast = Cast::default();
        let flour = house.origin + house.decks["flour"].center;
        let nook = house.origin + house.decks["library"].center + NOOK;
        let prints = footprints(&mut cast, flour)?;
        let (chair, leaf) = nook_for_two(&mut cast, nook)?;
        let candle = Candle::new(&mut cast, "candlestick", nook + Vec3::new(-0.1, TABLE_HIGH, 0.32), 1.)?;
        let solid = |c: Vec3, size: Vec3| engine::solids::Solid::cuboid(c + Y * size.y * 0.5, size * 0.5, 0.);
        Ok(Self {
            boxes: vec![
                solid(nook, Vec3::new(0.95, TABLE_HIGH, 0.95)),
                solid(nook - X * 1.02, Vec3::new(0.8, 1., 0.8)),
                solid(nook + Vec3::new(1.32, 0., 0.12), Vec3::new(0.85, 1., 0.85)),
                solid(flour + Vec3::new(-3.55, 0., -2.75), Vec3::new(0.7, 0.5, 0.65)),
            ],
            solids: None,
            steam: Plume::new(steam(nook + Vec3::new(0.27, TABLE_HIGH + 0.1, 0.24), 0.05).with_rate(11.).with_lifetime(1.5)),
            piano: piano::Piano::prepare(house)?,
            cast,
            flour,
            prints,
            walked: None,
            nook,
            candle,
            chair,
            leaf,
            turned: 0.,
            paged: None,
        })
    }

    fn walk(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        let near = see.eye.distance_squared(self.flour) < REACH_M * REACH_M && !see.who.done(FINALE);
        let now = see.now.seconds;
        if !near {
            if self.walked.take().is_some() {
                for p in &self.prints {
                    self.cast.show(world, p.entity, false)?;
                }
            }
            return Ok(());
        }
        let into = now.rem_euclid(WALK_S) as f32;
        let last = self.walked.replace(now);
        for p in &self.prints {
            let t = into - p.when;
            let share = seen(t);
            self.cast.show(world, p.entity, share > 0.02)?;
            if share <= 0.02 {
                continue;
            }
            let foot = place(self.flour + p.at).with_yaw_deg(p.yaw).with_scale(1.12);
            self.cast.put(world, p.entity, foot.with_tint(Color { r: 1., g: 1., b: 1., a: share }))?;
            // The foot comes down now: a breath of flour goes up.
            if last.is_some_and(|l| now - l < 0.5 && t >= 0. && f64::from(t) < now - l) {
                let puff = ParticleEmitter::dust(self.flour + p.at + Y * 0.03, 0.12, make::flour()).with_burst_count(4).with_velocity(Y * 0.14).with_lifetime(1.3);
                world.particles_mut().burst(puff)?;
            }
        }
        Ok(())
    }

    fn read(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        let away = see.eye.distance(self.nook);
        let at_peace = see.who.done(FINALE);
        self.candle.step(world, see)?;
        self.steam.show(world, away < REACH_M && !at_peace)?;
        if away > REACH_M {
            self.paged = None;
            return Ok(());
        }
        // Hers stands as she left it; afterwards somebody has put it back.
        let hers = if at_peace { place(self.nook + X * 1.02).with_yaw_deg(-90.) } else { place(self.nook + Vec3::new(1.38, 0., 0.14)).with_yaw_deg(-122.) };
        self.cast.put(world, self.chair, hers)?;
        let page = (see.now.seconds / PAGE_S).floor();
        let company = see.who.feet.is_some_and(|p| p.distance(self.nook) < 2.3);
        if self.paged.replace(page).is_some_and(|was| was != page) && !company && !at_peace {
            self.turned = 0.001;
            see.heard.push(("ada_page", self.nook + Y));
        }
        if self.turned > 0. {
            self.turned += see.dt / 1.5;
            if self.turned >= 1. {
                self.turned = 0.;
            }
        }
        self.cast.show(world, self.leaf, self.turned > 0.)?;
        let over = 6. + 168. * ease(self.turned);
        self.cast.put(world, self.leaf, place(self.nook + BOOK + Y * 0.052).with_yaw_deg(BOOK_YAW).with_roll_deg(over))
    }
}

/// The open book before her place, a folio; the leaf turns about its back.
const BOOK: Vec3 = Vec3::new(0.12, TABLE_HIGH, -0.1);
const BOOK_YAW: f32 = 90.;

fn footprints(cast: &mut Cast, flour: Vec3) -> EngineResult<Vec<Print>> {
    let mut spill = make::spill(SPILL_SIZE, 77)?;
    spill.smooth_normals(60.);
    cast.add(make::matt(spill, 0.97), place(flour + SPILL));
    cast.add(make::matt(make::spill(Vec2::new(0.42, 0.3), 12)?, 0.97), place(flour + Vec3::new(1.6, 0.004, -2.2)));
    // What it was spilled from.
    let jar = prop("canister")?;
    cast.add(jar.clone(), place(flour + Vec3::new(-2.75, 0.13, -2.45)).with_yaw_deg(-35.).with_roll_deg(-93.).with_scale(1.8));
    let basket = prop("basket")?;
    cast.add(basket, place(flour + Vec3::new(-3.55, 0., -2.75)).with_yaw_deg(20.).with_scale(1.2));
    let whole: f32 = WALK.windows(2).map(|w| w[0].distance(w[1])).sum();
    // Bare floor shows where the flour is trodden through; past it, flour from her soles.
    let bare = Color { a: 0.8, ..rgb(112, 122, 140) };
    let mut prints = vec![];
    let count = (whole / STRIDE_M) as usize;
    let mut when = 1.5;
    for i in 0..count {
        let (p, dir) = along(i as f32 * STRIDE_M);
        let s = if i % 2 == 0 { 1. } else { -1. };
        // Halfway she stops, both feet side by side, and stands on her toes.
        let tiptoe = i == count / 2 || i == count / 2 + 1;
        let own = (p - SPILL).with_y(0.) / Vec3::new(SPILL_SIZE.x, 1., SPILL_SIZE.y);
        let inside = own.length() < 0.9;
        let steps_out = if inside { 0. } else { (i as f32 - count as f32 * 0.6).max(1.) };
        let tone = if inside { bare } else { Color { a: (0.85 - 0.11 * steps_out).max(0.2), ..make::flour() } };
        let side = dir.cross(Y);
        let at = p + side * s * 0.085 + Y * if inside { SPILL.y + make::heaped(own.length() * 0.9) + 0.0025 } else { 0.0045 };
        let at = if i == count / 2 + 1 { at - dir * STRIDE_M * 0.94 } else { at };
        let entity = cast.add(sole(s, tiptoe, tone)?.prepare(), place(flour + at));
        prints.push(Print { entity, at, yaw: solvane_base::flat::yaw_of(dir), when });
        when += if i == count / 2 + 1 { STEP_S * 4. } else if tiptoe { STEP_S * 0.6 } else { STEP_S };
    }
    Ok(prints)
}

/// Two easy chairs at a round table; the numbers of hers and of the loose page.
fn nook_for_two(cast: &mut Cast, nook: Vec3) -> EngineResult<(usize, usize)> {
    let mut top = Mesh::new();
    let edge = [(0., -0.045), (0.43, -0.045), (0.46, -0.03), (0.5, -0.026), (0.51, -0.012), (0.5, 0.), (0., 0.)];
    turned(&mut top, Vec3::ZERO, &edge, 40, rgb(150, 98, 62))?;
    cast.add(wood(top)?, place(nook + Y * TABLE_HIGH));
    let foot = prop("table_foot")?;
    cast.add(foot, place(nook));
    let chair = prop("armchair")?;
    cast.add(chair.clone(), place(nook - X * 1.02).with_yaw_deg(90.));
    let hers = cast.add(chair, place(nook + X * 1.02).with_yaw_deg(-90.));
    let cup = prop("cup")?;
    cast.add(cup.clone(), place(nook + Vec3::new(0.27, TABLE_HIGH, 0.24)).with_yaw_deg(50.).with_scale(1.25));
    cast.add(cup, place(nook + Vec3::new(-0.3, TABLE_HIGH, -0.2)).with_yaw_deg(-140.).with_scale(1.25));
    let (book, leaf) = open_book()?;
    cast.add(book, place(nook + BOOK).with_yaw_deg(BOOK_YAW));
    let leaf = cast.add(leaf, place(nook + BOOK + Y * 0.052).with_yaw_deg(BOOK_YAW));
    Ok((hers, leaf))
}

/// An open folio, its back along Z, and one leaf of it that lies to +X.
fn open_book() -> EngineResult<(PreparedMesh, PreparedMesh)> {
    let (wide, tall) = (0.2, 0.3);
    let paper = rgb(236, 224, 196);
    let ink = rgb(104, 88, 78);
    let mut m = Mesh::new();
    m.add_box(Vec3::new(0., 0.006, 0.), Vec3::new(wide * 2. + 0.03, 0.012, tall + 0.03), rgb(52, 98, 74))?;
    const N: usize = 8;
    // The pages rise from the back and fall to their edge.
    let swell = |t: f32| 0.012 + 0.036 * (1. - t).powf(0.6) * (0.35 + 2.6 * t).min(1.);
    let quad = |m: &mut Mesh, p: [Vec3; 4], c: Color| -> EngineResult<()> {
        let mut ids = vec![];
        for p in p {
            let id = m.add_point(p)?;
            m.set_point_color(id, c)?;
            ids.push(id);
        }
        m.add_face(&ids).map(|_| ())
    };
    for s in [-1., 1.] {
        for i in 0..N {
            let (a, b) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
            let spot = |t: f32, z: f32, lift: f32| Vec3::new(s * t * wide, swell(t) + lift, z);
            let h = tall * 0.5;
            let mut four = [spot(a, h, 0.), spot(b, h, 0.), spot(b, -h, 0.), spot(a, -h, 0.)];
            if s < 0. {
                four.reverse();
            }
            quad(&mut m, four, paper)?;
            for z in [-1., 1.] {
                let mut end = [spot(a, z * h, 0.), Vec3::new(s * a * wide, 0.011, z * h), Vec3::new(s * b * wide, 0.011, z * h), spot(b, z * h, 0.)];
                if s * z < 0. {
                    end.reverse();
                }
                quad(&mut m, end, rgb(214, 200, 168))?;
            }
            // Lines of writing, ragged at their ends.
            if i > 0 && i + 1 < N {
                for row in 0..13 {
                    if (row * 5 + i * 3) % 11 == 0 && i > 4 {
                        continue;
                    }
                    let z = -h + 0.035 + row as f32 * 0.018;
                    let mut line = [spot(a, z + 0.005, 0.0012), spot(b, z + 0.005, 0.0012), spot(b, z, 0.0012), spot(a, z, 0.0012)];
                    if s < 0. {
                        line.reverse();
                    }
                    quad(&mut m, line, ink)?;
                }
            }
        }
    }
    let mut leaf = Mesh::new();
    let arch = |t: f32| 0.035 * (t * TAU * 0.5).sin();
    for i in 0..N {
        let (a, b) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
        let spot = |t: f32, z: f32, lift: f32| Vec3::new(t * wide * 0.98, arch(t) + lift, z * tall * 0.49);
        quad(&mut leaf, [spot(a, 1., 0.0006), spot(b, 1., 0.0006), spot(b, -1., 0.0006), spot(a, -1., 0.0006)], paper)?;
        quad(&mut leaf, [spot(a, -1., -0.0006), spot(b, -1., -0.0006), spot(b, 1., -0.0006), spot(a, 1., -0.0006)], paper)?;
    }
    Ok((make::matt(m, 0.85), make::matt(leaf, 0.85)))
}

impl Part for Traces {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        if !self.boxes.is_empty() {
            self.solids = Some(world.add_solids(std::mem::take(&mut self.boxes))?);
        }
        if !self.cast.enter(world, 4)? {
            return Ok(false);
        }
        // Until somebody is near there is no print and no loose page.
        for k in self.prints.iter().map(|p| p.entity).chain([self.leaf]) {
            self.cast.show(world, k, false)?;
        }
        self.piano.enter(world)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        self.walk(world, see)?;
        self.read(world, see)?;
        self.piano.step(world, see)
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        Some(self.cast.all().chain(self.piano.all()).collect())
    }

    fn leave(&mut self, world: &mut World) {
        self.piano.leave(world);
        self.steam.leave(world);
        self.candle.leave(world);
        self.cast.leave(world);
        if let Some(id) = self.solids.take() {
            world.remove_solids(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn her_steps_come_one_by_one_and_are_gone_before_the_next_walk() {
        let whole: f32 = WALK.windows(2).map(|w| w[0].distance(w[1])).sum();
        let count = whole / STRIDE_M;
        let last = 1.5 + STEP_S * (count + 4.);
        assert!(f64::from(last + STAY_S + FADE_S) < WALK_S, "the last print outlives its round");
        assert_eq!((seen(-0.1), seen(3.), seen(STAY_S + FADE_S)), (0., 1., 0.));
    }

    #[test]
    fn the_book_can_be_read_from_above() {
        let (book, leaf) = open_book().unwrap();
        for m in [book.built(), leaf.built()] {
            assert!(engine::inside_out::find(m).is_empty());
        }
    }

    #[test]
    fn a_print_lies_face_up_with_five_toes() {
        for (s, tiptoe) in [(1., false), (-1., false), (1., true)] {
            let m = sole(s, tiptoe, make::flour()).unwrap().build();
            for t in m.indices.as_chunks::<3>().0 {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.positions[i as usize]);
                assert!((b - a).cross(c - a).y > 0., "side {s}, tiptoe {tiptoe}");
            }
        }
    }
}
