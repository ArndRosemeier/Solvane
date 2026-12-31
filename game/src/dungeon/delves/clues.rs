//! What gives a secret away, built into the world for everybody to see: prints that end at a wall,
//! a web that stirs in no wind, scrapes on the floor, clean joints, light through a crack. Whoever
//! has noticed it sees its clues a little brighter, and nothing else changes.
//!
//! Everything is made in the secret's own frame: its foot, +Z out of its face.
use super::false_wall::{Skin, PIN_X};
use crate::dungeon::landmarks::forms::{dimmed, root};
use crate::dungeon::landmarks::web;
use crate::host::Host;
use crate::intent::PlayerId;
use engine::rng::smoothstep;
use engine::prelude::*;
use solvane_areas::dungeon::{Clue, Hides, Secret, FALSE_WALL_M};
use solvane_areas::noise::Rng;
use solvane_base::rng::name_hash;

/// How far a thing on the floor lies over it.
const OVER_M: f32 = 0.006;
/// How much of its own colour a noticed clue gives off, on top of the light it gets.
const STANDS_OUT: f32 = 0.55;
/// It takes so long to do so (s).
const COMES_OUT_S: f32 = 1.2;
/// Beyond this nobody's clues are looked after (m).
const TENDED_M: f32 = 26.;
const FIRELIGHT: [u8; 3] = [255, 178, 96];

/// A clue's look: its own, and brighter by `params[0].x`; `params[0].y` is light of its own.
const LOOK: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    o.emission = base.emission + base.color.rgb * (m.params[0].x + m.params[0].y);
    return o;
}
"#;

/// The materials of all clues of the world. Engine holds 512 of them and there are more clues than
/// that, so whoever stands out has one of its own only as long as it does.
#[derive(Default)]
struct Looks {
    /// Of all that nobody has noticed: the light of its own, and the material.
    resting: Vec<(f32, CustomMaterialId)>,
    /// Those that nobody wears at the moment.
    spare: Vec<CustomMaterialId>,
}

fn look(more: f32, glow: f32) -> CustomMaterial {
    CustomMaterial::new("clue", LOOK).param(0, [more, glow, 0., 0.])
}

impl Looks {
    fn resting(&mut self, world: &mut World, glow: f32) -> EngineResult<CustomMaterialId> {
        if let Some((_, id)) = self.resting.iter().find(|(g, _)| *g == glow) {
            return Ok(*id);
        }
        let id = world.add_material(look(0., glow))?;
        self.resting.push((glow, id));
        Ok(id)
    }

    /// Shows `sign` brighter by `more`, 0 for as it is.
    fn show(&mut self, world: &mut World, sign: &mut LiveSign, more: f32) -> EngineResult<()> {
        if more <= 0. {
            if let Some(own) = sign.own.take() {
                self.spare.push(own);
                let rest = self.resting(world, sign.glow)?;
                world.set_custom_material(sign.entity, rest)?;
            }
            return Ok(());
        }
        if let Some(own) = sign.own {
            return world.set_material_param(own, 0, [more, sign.glow, 0., 0.]);
        }
        let own = match self.spare.pop() {
            Some(id) => {
                world.set_material_param(id, 0, [more, sign.glow, 0., 0.])?;
                id
            }
            None => world.add_material(look(more, sign.glow))?,
        };
        sign.own = Some(own);
        world.set_custom_material(sign.entity, own)
    }
}

/// The floor's height at (x, z) of the secret's own frame, over its foot.
pub(super) type Floor<'a> = &'a dyn Fn(f32, f32) -> f32;

#[derive(engine_shelf::Keep)]
struct Sign {
    mesh: PreparedMesh,
    /// In the secret's own frame.
    at: Place,
    /// None: the thing gives itself away (`finds.rs`).
    kind: Option<Clue>,
    /// Whether it is still there when the secret is out.
    stays: bool,
}

/// One secret's clues, made on the land worker.
#[derive(engine_shelf::Keep)]
pub(super) struct Clues {
    id: String,
    base: Place,
    signs: Vec<Sign>,
}

struct Maker<'a> {
    skin: &'a Skin,
    floor: Floor<'a>,
    rng: Rng,
}

impl Clues {
    pub fn make(secret: &Secret, skin: &Skin, floor: Floor) -> EngineResult<Self> {
        let [x, y, z] = secret.at;
        let signs = Self::signs(secret, skin, floor)?.into_iter().map(|(mesh, at, kind)| Sign { mesh: mesh.prepare(), at, kind: Some(kind), stays: matches!(kind, Clue::Footprints | Clue::Paws | Clue::Scratches) }).collect();
        Ok(Self { id: secret.id.clone(), base: Place::new(x, y, z).with_yaw_deg(secret.yaw_deg), signs })
    }

    /// Of something small, that is its own clue.
    pub fn itself(secret: &Secret, sign: Mesh, stays: bool) -> Self {
        let [x, y, z] = secret.at;
        let sign = Sign { mesh: sign.prepare(), at: Place::new(0., 0., 0.), kind: None, stays };
        Self { id: secret.id.clone(), base: Place::new(x, y, z).with_yaw_deg(secret.yaw_deg), signs: vec![sign] }
    }

    /// [`Self::itself`] for a sign that many share, `at` in the secret's own frame.
    pub fn lying(secret: &Secret, mesh: PreparedMesh, at: Place) -> Self {
        let [x, y, z] = secret.at;
        let base = Place::new(x, y, z).with_yaw_deg(secret.yaw_deg);
        Self { id: secret.id.clone(), base, signs: vec![Sign { mesh, at, kind: None, stays: false }] }
    }

    /// Each clue's mesh and where it is in the secret's own frame.
    fn signs(secret: &Secret, skin: &Skin, floor: Floor) -> EngineResult<Vec<(Mesh, Place, Clue)>> {
        let mut maker = Maker { skin, floor, rng: Rng::new(name_hash(0xc1e5, &secret.id)) };
        let mut signs = vec![];
        for &kind in &secret.clues {
            let (mesh, at) = match kind {
                Clue::Footprints => (maker.footprints()?, Place::new(0., 0., 0.)),
                Clue::Paws => (maker.paws()?, Place::new(0., 0., 0.)),
                Clue::Scratches => (maker.scratches()?, Place::new(0., 0., 0.)),
                Clue::CleanJoint => (maker.joint()?, Place::new(0., 0., 0.)),
                Clue::Light => (maker.crack()?, Place::new(0., 0., 0.)),
                Clue::Draught => maker.cobweb()?,
            };
            signs.push((mesh, at, kind));
        }
        Ok(signs)
    }

    fn spawn(self, world: &mut World, host: &Host, looks: &mut Looks) -> EngineResult<LiveClues> {
        let mut signs = vec![];
        let to_world = |p: Vec3| self.base.to_matrix().transform_point3(p);
        for s in self.signs {
            let glow = if s.kind == Some(Clue::Light) { 3.5 } else { 0. };
            let mut at = s.at;
            at.position = to_world(s.at.position);
            at.yaw_degrees += self.base.yaw_degrees;
            let entity = world.place_prepared(s.mesh, at)?;
            world.set_passable(entity, true)?;
            let rest = looks.resting(world, glow)?;
            world.set_custom_material(entity, rest)?;
            let lamp = (s.kind == Some(Clue::Light))
                .then(|| world.add_lamp(Lamp::point(to_world(CRACK_LIGHT), rgb(FIRELIGHT[0], FIRELIGHT[1], FIRELIGHT[2]), 0.5, 2.6)))
                .transpose()?;
            signs.push(LiveSign { entity, at, sways: s.kind == Some(Clue::Draught), stays: s.stays, lamp, glow, own: None });
        }
        let mut live = LiveClues { id: self.id, foot: self.base.position, signs, out: 0., told: 0., shown: true };
        if host.mechanism_open(&live.id) {
            live.show(world, false)?;
        }
        Ok(live)
    }
}

/// Before the crack, a hand over the floor.
const CRACK_LIGHT: Vec3 = Vec3::new(1.28, 0.35, FALSE_WALL_M * 0.5 + 0.25);

struct LiveSign {
    entity: EntityId,
    at: Place,
    sways: bool,
    stays: bool,
    lamp: Option<LampId>,
    /// Light of its own.
    glow: f32,
    /// The material it wears while it stands out.
    own: Option<CustomMaterialId>,
}

/// The clues of all dungeons, in the world.
pub(super) struct Shown {
    all: Vec<LiveClues>,
    looks: Looks,
}

impl Shown {
    pub fn spawn(all: Vec<Clues>, world: &mut World, host: &Host) -> EngineResult<Self> {
        let mut looks = Looks::default();
        let all = all.into_iter().map(|c| c.spawn(world, host, &mut looks)).collect::<EngineResult<_>>()?;
        Ok(Self { all, looks })
    }

    /// `who` looks on.
    pub fn sync(&mut self, world: &mut World, host: &Host, who: PlayerId, clock_s: f32, dt: f32) -> EngineResult<()> {
        self.all.iter_mut().try_for_each(|c| c.sync(world, &mut self.looks, host, who, clock_s, dt))
    }
}

struct LiveClues {
    id: String,
    foot: Vec3,
    signs: Vec<LiveSign>,
    /// How far they stand out, 0 to 1, and how far they were shown to last.
    out: f32,
    told: f32,
    /// Whether those that hang on the wall are there: they go when it turns.
    shown: bool,
}

impl LiveClues {
    fn sync(&mut self, world: &mut World, looks: &mut Looks, host: &Host, who: PlayerId, clock_s: f32, dt: f32) -> EngineResult<()> {
        let near = host.player(who).is_some_and(|p| Vec3::from_array(p.feet).distance(self.foot) < TENDED_M);
        if !near {
            self.out = 0.;
            return self.stand_out(world, looks);
        }
        let open = host.mechanism_open(&self.id);
        if self.shown == open {
            self.show(world, !open)?;
        }
        let to = if !open && host.noticed(who, &self.id) { 1. } else { 0. };
        let step = dt / COMES_OUT_S;
        self.out += (to - self.out).clamp(-step, step);
        self.stand_out(world, looks)?;
        for s in self.signs.iter().filter(|s| s.sways && self.shown) {
            // It breathes: a long swell with a flutter on it.
            let blows = 0.55 + 0.45 * (clock_s * 0.9).sin();
            let sway = 5. + 11. * blows + 3.5 * blows * (clock_s * 7.3).sin();
            world.set_place(s.entity, s.at.with_pitch_deg(-sway))?;
        }
        Ok(())
    }

    /// Shows them as far out as they are.
    fn stand_out(&mut self, world: &mut World, looks: &mut Looks) -> EngineResult<()> {
        if self.out != self.told {
            self.told = self.out;
            let more = smoothstep(0., 1., self.out) * STANDS_OUT;
            for s in &mut self.signs {
                looks.show(world, s, more)?;
            }
        }
        Ok(())
    }

    /// Puts what hangs on the wall there, or takes it away. Prints, scrapes and words stay.
    fn show(&mut self, world: &mut World, shown: bool) -> EngineResult<()> {
        self.shown = shown;
        for s in self.signs.iter_mut().filter(|s| !s.stays) {
            world.set_unseen(s.entity, !shown)?;
            if let Some(id) = s.lamp {
                let mut lamp = world.lamp(id).cloned().ok_or_else(|| EngineError::InvalidValue("the lamp of a crack is gone".into()))?;
                lamp.intensity = if shown { 0.5 } else { 0. };
                world.set_lamp(id, lamp)?;
            }
        }
        Ok(())
    }
}

impl Maker<'_> {
    fn on_floor(&self, m: &mut Mesh, x: f32, z: f32, up: f32, c: Color) -> EngineResult<PointId> {
        let p = m.add_point(Vec3::new(x, (self.floor)(x, z) + up, z))?;
        m.set_point_color(p, c)?;
        Ok(p)
    }

    /// Mud from somebody's soles: a dark wet patch and the paler rim it was pressed up to.
    fn print(&self, m: &mut Mesh, c: Vec2, along: Vec2, size: f32, mud: Color) -> EngineResult<()> {
        const SIDES: usize = 24;
        let side = Vec2::new(-along.y, along.x);
        // Half as wide as a sole is, from heel (-1) to toe (1): broad at the ball, narrow at the waist.
        let sole = |t: f32| 0.034 + 0.026 * (-((t - 0.45) / 0.36).powi(2)).exp() + 0.012 * (-((t + 0.7) / 0.25).powi(2)).exp();
        let ring = |m: &mut Mesh, k: f32, up: f32, c0: Color| -> EngineResult<Vec<PointId>> {
            (0..SIDES)
                .map(|i| {
                    let a = std::f32::consts::TAU * i as f32 / SIDES as f32;
                    // (This way round it looks up.)
                    let p = c + (side * a.cos() * sole(a.sin()) + along * a.sin() * 0.165) * size * k;
                    self.on_floor(m, p.x, p.y, up, c0)
                })
                .collect()
        };
        let mid = self.on_floor(m, c.x, c.y, OVER_M, dimmed(mud, 0.28))?;
        let rings = [ring(m, 0.8, OVER_M, dimmed(mud, 0.32))?, ring(m, 1., OVER_M + 0.009, mud)?, ring(m, 1.16, -0.004, dimmed(mud, 0.6))?];
        for i in 0..SIDES {
            let j = (i + 1) % SIDES;
            m.add_triangle(mid, rings[0][i], rings[0][j])?;
            for r in 1..rings.len() {
                m.add_quad(rings[r - 1][i], rings[r][i], rings[r][j], rings[r - 1][j])?;
            }
        }
        Ok(())
    }

    /// Somebody walked up to the wall and did not come back. The last print is half under it.
    fn footprints(&mut self) -> EngineResult<Mesh> {
        const STRIDE_M: f32 = 0.5;
        let mut m = Mesh::new();
        let face = FALSE_WALL_M * 0.5;
        let from_x = self.rng.range([0.2, 0.7]);
        let drift = self.rng.range([-0.9, 0.9]);
        for i in 0..10 {
            let z = face + 0.04 + STRIDE_M * i as f32;
            let left = if i % 2 == 0 { 1. } else { -1. };
            let way = Vec2::new(-drift * 0.16 * (z * 0.2), -1.).normalize();
            let x = from_x + drift * (z * 0.22).powi(2) + left * 0.12;
            let mud = dimmed(rgb(134, 108, 78), self.rng.range([0.75, 1.]));
            let turn = Vec2::from_angle(left * 0.12).rotate(way);
            let c = Vec2::new(x, z);
            // The mud wears off the sole towards the wall.
            let worn = 1.05 + 0.03 * i as f32;
            self.print(&mut m, c, turn, worn, mud)?;
        }
        m.smooth_normals(60.);
        Ok(m)
    }

    /// A cat went the same way, one paw before the other as cats walk, and sat down there once.
    fn paws(&mut self) -> EngineResult<Mesh> {
        const STEP_M: f32 = 0.19;
        let mut m = Mesh::new();
        let from_x = self.rng.range([-0.7, -0.3]);
        let bend = self.rng.range([0.5, 0.9]);
        for i in 0..26 {
            let z = FALSE_WALL_M * 0.5 + 0.05 + STEP_M * i as f32;
            let on = |z: f32| from_x + bend * (z * 0.5).sin() * 0.7;
            let way = Vec2::new(on(z - 0.1) - on(z), -0.1).normalize();
            let left = if i % 2 == 0 { 1. } else { -1. };
            let c = Vec2::new(on(z) + left * 0.035, z);
            let dust = dimmed(rgb(118, 100, 78), self.rng.range([0.7, 1.]));
            self.paw(&mut m, c, way, 1.5, dust)?;
        }
        m.smooth_normals(60.);
        Ok(m)
    }

    /// The pad and four toes before it.
    fn paw(&self, m: &mut Mesh, c: Vec2, along: Vec2, size: f32, dust: Color) -> EngineResult<()> {
        const SIDES: usize = 10;
        let side = Vec2::new(-along.y, along.x);
        let spots = [(0., -0.008, 0.019), (-0.024, 0.017, 0.0085), (-0.009, 0.027, 0.0095), (0.009, 0.027, 0.0095), (0.024, 0.017, 0.0085)];
        for (x, z, r) in spots {
            let at = c + (side * x + along * z) * size;
            let ring = |m: &mut Mesh, k: f32, up: f32, c0: Color| -> EngineResult<Vec<PointId>> {
                (0..SIDES)
                    .map(|i| {
                        let p = at + Vec2::from_angle(std::f32::consts::TAU * i as f32 / SIDES as f32) * Vec2::new(-1., 1.) * r * size * k;
                        self.on_floor(m, p.x, p.y, up, c0)
                    })
                    .collect()
            };
            let mid = self.on_floor(m, at.x, at.y, OVER_M, dimmed(dust, 0.4))?;
            let rings = [ring(m, 0.8, OVER_M, dimmed(dust, 0.5))?, ring(m, 1.15, -0.002, dust)?];
            for i in 0..SIDES {
                let j = (i + 1) % SIDES;
                m.add_triangle(mid, rings[0][i], rings[0][j])?;
                m.add_quad(rings[0][i], rings[1][i], rings[1][j], rings[0][j])?;
            }
        }
        Ok(())
    }

    /// Where the short end of the leaf swings out it has scraped the floor, over and over,
    /// and dragged grit along beyond its edge.
    fn scratches(&mut self) -> EngineResult<Mesh> {
        let mut m = Mesh::new();
        let short = self.skin.open[0] + PIN_X;
        let out = FALSE_WALL_M * 0.5 + 0.01;
        for i in 0..9 {
            let r = short * (1.22 - 0.095 * i as f32) + self.rng.range([-0.015, 0.015]);
            let from = (out / r).min(0.98).asin();
            let to = (90. + self.rng.range([-14., 6.])).to_radians();
            let half = self.rng.range([0.009, 0.026]);
            let pale = dimmed(rgb(228, 220, 204), self.rng.range([0.75, 1.]));
            let mut last: Option<[PointId; 2]> = None;
            const STEPS: usize = 16;
            for k in 0..=STEPS {
                let t = k as f32 / STEPS as f32;
                let a = from + (to - from) * t;
                let dir = Vec2::new(-a.cos(), a.sin());
                // It fades out where the leaf stops.
                let half = half * (1. - t * t * 0.9) * (0.75 + 0.25 * (t * 31. + i as f32).sin());
                let [near, far] = [r - half, r + half].map(|r| Vec2::new(PIN_X, 0.) + dir * r);
                let row = [self.on_floor(&mut m, near.x, near.y, OVER_M, pale)?, self.on_floor(&mut m, far.x, far.y, OVER_M, pale)?];
                if let Some([n, f]) = last {
                    m.add_quad(n, f, row[1], row[0])?;
                }
                last = Some(row);
            }
        }
        Ok(m)
    }

    /// A strip on the wall's face from `a` to `b` (x, y), `half` wide.
    fn strip(&self, m: &mut Mesh, a: Vec2, b: Vec2, half: f32, up: f32, c: Color) -> EngineResult<()> {
        let side = (b - a).perp().normalize_or_zero() * half;
        let n = (a.distance(b) / 0.1).ceil().max(1.) as usize;
        let mut last: Option<[PointId; 2]> = None;
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            let row = [p + side, p - side].map(|q| Vec3::new(q.x, q.y, self.skin.face(q.x, q.y).max(self.skin.face(p.x, p.y)) + up));
            let ids = [m.add_point(row[0])?, m.add_point(row[1])?];
            for id in ids {
                m.set_point_color(id, c)?;
            }
            if let Some([l, r]) = last {
                m.add_quad(l, r, ids[1], ids[0])?;
            }
            last = Some(ids);
        }
        Ok(())
    }

    /// The outline of the leaf, from the floor up one side, across and down the other.
    fn seam(&self) -> [[Vec2; 2]; 3] {
        let [ho, h] = self.skin.open;
        [[Vec2::new(-ho, 0.03), Vec2::new(-ho, h)], [Vec2::new(-ho, h), Vec2::new(ho, h)], [Vec2::new(ho, h), Vec2::new(ho, 0.03)]]
    }

    /// The dirt of years lies in every joint but these.
    fn joint(&mut self) -> EngineResult<Mesh> {
        let mut m = Mesh::new();
        for [a, b] in self.seam() {
            let long = a.distance(b);
            let mut from = 0.;
            while from < long {
                let to = (from + self.rng.range([0.12, 0.5])).min(long);
                let [p, q] = [from, to].map(|d| a.lerp(b, d / long));
                let pale = dimmed(rgb(226, 216, 196), self.rng.range([0.7, 1.]));
                self.strip(&mut m, p, q, self.rng_half(from), 0.004, pale)?;
                self.strip(&mut m, p, q, 0.003, 0.006, rgb(16, 14, 12))?;
                // Some of it is still full of dirt.
                from = to + self.rng.range([0., 0.16]);
            }
        }
        Ok(m)
    }

    fn rng_half(&self, at: f32) -> f32 {
        0.015 + 0.005 * (at * 9.).sin()
    }

    /// A slit at the free end with a fire somewhere behind it.
    fn crack(&mut self) -> EngineResult<Mesh> {
        let mut m = Mesh::new();
        let [ho, h] = self.skin.open;
        let fire = rgb(FIRELIGHT[0], FIRELIGHT[1], FIRELIGHT[2]);
        let mut y = 0.04;
        while y < h * 0.62 {
            let to = y + self.rng.range([0.1, 0.34]);
            let half = 0.0035 + 0.0035 * self.rng.f32();
            self.strip(&mut m, Vec2::new(ho, y), Vec2::new(ho, to), half, 0.005, fire)?;
            y = to + self.rng.range([0.01, 0.07]);
        }
        Ok(m)
    }

    /// A web across the upper corner of the free end, hung from its top so that it can swing.
    fn cobweb(&mut self) -> EngineResult<(Mesh, Place)> {
        let mut m = Mesh::new();
        let [ho, h] = self.skin.open;
        let hangs = Place::new(ho - 0.2, h - 0.35, FALSE_WALL_M * 0.5 + 0.02);
        web(&mut m, Vec3::new(0., -0.38, 0.03), [Vec3::X * 0.42, Vec3::Y * 0.4], 1.05, 0.22, &mut self.rng)?;
        // Threads that have come loose show it best.
        for i in 0..5 {
            let x = -0.3 + 0.15 * i as f32;
            let long = self.rng.range([0.3, 0.7]);
            let silk = crate::dungeon::landmarks::silk();
            root(&mut m, [(Vec3::new(x, -0.6, 0.03), 0.0024), (Vec3::new(x + 0.03, -0.6 - long * 0.5, 0.06), 0.002), (Vec3::new(x, -0.6 - long, 0.04), 0.0015)], 0., silk)?;
        }
        Ok((m, hangs))
    }
}

fn a_wall(id: &str, at: [f32; 3], clues: Vec<Clue>) -> Secret {
    Secret { id: id.into(), is: Hides::Wall, within: None, at, yaw_deg: 0., wide_m: 0., distance_m: 6., clues }
}

/// A false wall for each clue side by side, 7 m apart, on a level floor, and one that stands open:
/// of the linings named in `SIGHT_OF` one after the other, or of a brick cellar. 14 m before them the
/// small finds.
pub(crate) fn show(art: &mut crate::towns::landmarks::Art, at: Place) -> EngineResult<()> {
    use super::false_wall::{FalseWall, Paints};
    use solvane_areas::dungeon::DoorwayFrame;
    let paints = Paints::load(&crate::game_root().join("../data"))?;
    let of = engine::env::text("SIGHT_OF").unwrap_or_else(|| "thornwall_cellars".into());
    let linings: Vec<&str> = of.split(',').collect();
    let all = [Clue::Footprints, Clue::Paws, Clue::Scratches, Clue::CleanJoint, Clue::Light, Clue::Draught];
    for i in 0..=all.len() {
        let foot = at.position + Vec3::X * 7. * i as f32;
        let id = format!("shown_{i}");
        let secret = a_wall(&id, foot.to_array(), all.get(i).copied().into_iter().collect());
        let frame = DoorwayFrame::fitted(secret.at, 0., 2.7, 3., 4.4, 3.8).thin(FALSE_WALL_M);
        let wall = FalseWall::build(&frame, paints.of(linings[i % linings.len()])?, &id)?;
        let stands = Place::new(foot.x, foot.y - wall.skin.down, foot.z);
        art.add(wall.stands, stands);
        let base = Place::new(foot.x, foot.y, foot.z);
        let turned = super::leaves::hung(base, FalseWall::turns(&wall.skin)).at(if i == all.len() { 1. } else { 0. });
        art.add(wall.leaf, turned);
        for (mesh, own, _) in Clues::signs(&secret, &wall.skin, &|_, _| 0.)? {
            art.add(mesh, Place { position: foot + own.position, ..own });
        }
    }
    super::finds::show(art, Place { position: at.position + Vec3::Z * 14., ..at }, paints.of(linings[0])?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::delves::false_wall::{FalseWall, Paints};
    use solvane_areas::dungeon::DoorwayFrame;

    /// Each clue once had a material of its own. The dungeons grew to 552 of them, Engine holds
    /// 512, and no world loaded any more (1.263 to 1.265).
    #[test]
    fn clues_share_their_materials_and_give_them_back() {
        let (mut world, mut looks) = (World::new(), Looks::default());
        let bit = Shape::box_at((0., 0., 0.), (0.1, 0.1, 0.1), rgb(200, 200, 200)).unwrap();
        let mut signs: Vec<LiveSign> = (0..600)
            .map(|i| {
                let glow = if i % 9 == 0 { 3.5 } else { 0. };
                let entity = world.spawn(bit.clone());
                let rest = looks.resting(&mut world, glow).unwrap();
                world.set_custom_material(entity, rest).unwrap();
                LiveSign { entity, at: Place::new(0., 0., 0.), sways: false, stays: true, lamp: None, glow, own: None }
            })
            .collect();
        assert_eq!(world.custom_material_count(), 2);
        // Two at a time stand out, each as far as it is itself, on a walk past all of them.
        for two in signs.chunks_mut(2) {
            looks.show(&mut world, &mut two[0], 0.2).unwrap();
            looks.show(&mut world, &mut two[1], 0.4).unwrap();
            looks.show(&mut world, &mut two[0], 0.3).unwrap();
            for (s, more) in two.iter().zip([0.3, 0.4]) {
                assert_eq!(world.custom_material(s.own.unwrap()).unwrap().params[0], [more, s.glow, 0., 0.]);
            }
            for s in two {
                looks.show(&mut world, s, 0.).unwrap();
                assert!(s.own.is_none());
            }
        }
        assert_eq!(world.custom_material_count(), 4);
        for (glow, id) in looks.resting {
            assert_eq!(world.custom_material(id).unwrap().params[0], [0., glow, 0., 0.], "nobody turns up what all wear");
        }
    }

    /// A floor that is not level, so that whatever lies on it has to follow.
    fn hilly(x: f32, z: f32) -> f32 {
        0.05 * (x * 2.).sin() + 0.04 * (z * 1.7).cos()
    }

    fn wall(lining: &str) -> FalseWall {
        let paints = Paints::load(solvane_base::repo::data()).unwrap();
        let frame = DoorwayFrame::fitted([3., 7.3, -2.], 0., 2.7, 3., 4.4, 3.8).thin(FALSE_WALL_M);
        FalseWall::bare(&frame, paints.of(lining).unwrap(), "w").unwrap()
    }

    #[test]
    fn every_clue_lies_on_the_floor_or_hangs_on_the_face() {
        let wall = wall("natural");
        let clues = vec![Clue::Footprints, Clue::Paws, Clue::Scratches, Clue::CleanJoint, Clue::Light, Clue::Draught];
        let secret = a_wall("w", [3., 7.3, -2.], clues);
        for (mesh, at, kind) in Clues::signs(&secret, &wall.skin, &hilly).unwrap() {
            assert!(mesh.face_count() > 4, "{kind:?}");
            for p in &mesh.build().positions {
                let p = *p + at.position;
                match kind {
                    Clue::Footprints | Clue::Paws | Clue::Scratches => {
                        assert!((p.y - hilly(p.x, p.z)).abs() < 0.02, "{kind:?} at {p}");
                        assert!(p.z > 0.1 && p.z < 5.5, "{kind:?} at {p}");
                    }
                    _ => assert!((0. ..=3.2).contains(&p.y) && (0.2..0.5).contains(&p.z) && p.x.abs() < 1.8, "{kind:?} at {p}"),
                }
            }
        }
    }

    /// Everything on the floor looks up, and on the wall into the room.
    #[test]
    fn no_clue_is_turned_away() {
        let wall = wall("thornwall_cellars");
        let clues = vec![Clue::Footprints, Clue::Paws, Clue::Scratches, Clue::CleanJoint, Clue::Light];
        let secret = a_wall("w", [3., 7.3, -2.], clues);
        for (mesh, _, kind) in Clues::signs(&secret, &wall.skin, &|_, _| 0.).unwrap() {
            let out = if matches!(kind, Clue::Footprints | Clue::Paws | Clue::Scratches) { Vec3::Y } else { Vec3::Z };
            let built = mesh.build();
            for t in built.indices.chunks(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| built.positions[i as usize]);
                let n = (b - a).cross(c - a);
                assert!(n.length() < 1e-7 || n.normalize().dot(out) > 0.2, "{kind:?}: {n} at {a}");
            }
        }
    }
}
