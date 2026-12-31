//! What fills a dungeon's doorway, by [`DoorLook`]: built once on the land worker
//! in the door's own frame (its foot in the middle, +Z the side its yaw faces) and
//! moved from there by the host's marks. A door that takes several blows comes in
//! as many lots of pieces, one lot for each.
use super::{cut_stone, Motion, CELL_DOOR, IRON, RAISE_OPEN_M};
use crate::dungeon::landmarks::forms::{boss, dimmed, hoop, root};
use crate::dungeon::landmarks::hewn::{block, Dress, SAWN};
use crate::dungeon::landmarks::{bark, red_silk, rope, silk, web, wooden};
use crate::dungeon::weather;
use engine::prelude::*;
use solvane_areas::dungeon::{DoorLook, DoorOpens, DoorSpec};
use solvane_areas::noise::Rng;

const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
/// The blocks of a walled-up door are thinner than the jambs they are pushed into.
const STONE_HALF_M: f32 = 0.24;
/// How far below its lintel an arched leaf ends at the sides.
const ARCH_M: f32 = 0.72;

/// A piece of a door and the blow (from 1) that moves it. 0: it never moves.
#[derive(engine_shelf::Keep)]
pub(super) struct Piece {
    pub mesh: PreparedMesh,
    pub motion: Motion,
    pub blow: u8,
    /// It keeps its own body as it moves. Whatever has none is stood in for by
    /// one plain box until the door is open.
    pub solid: bool,
}

/// A door ready to be hung.
#[derive(engine_shelf::Keep)]
pub(super) struct Leaves {
    pub look: DoorLook,
    pub open_w: f32,
    pub open_h: f32,
    pub blows: u8,
    /// It is a mimic's: the door is gone the moment it is touched.
    pub bites: bool,
    pub pieces: Vec<Piece>,
}

/// A local pose as it stands in the world.
pub(super) fn on(base: Place, p: Place) -> Place {
    let mut out = p;
    out.position = base.to_matrix().transform_point3(p.position);
    out.yaw_degrees += base.yaw_degrees;
    out
}

pub(super) fn hung(base: Place, motion: Motion) -> Motion {
    match motion {
        Motion::Slide(poses) => Motion::Slide(poses.map(|p| on(base, p))),
        Motion::Swing { closed, arm, angle } => Motion::Swing { closed: on(base, closed), arm, angle },
    }
}

impl Leaves {
    pub fn seconds(&self) -> f32 {
        match self.look {
            DoorLook::Iron => 0.62,
            _ if self.bites => 0.02,
            DoorLook::Planks | DoorLook::Withies => 0.9,
            DoorLook::Boards => 0.4,
            DoorLook::Portcullis => 0.92,
            DoorLook::Web | DoorLook::RedWeb | DoorLook::Net => 1.3,
            DoorLook::Stone | DoorLook::Roots => 1.8,
            DoorLook::Wall => 2.2,
        }
    }

    /// Whether a plain box stands in for its body until it opens.
    pub fn boxed(&self) -> bool {
        !matches!(self.look, DoorLook::Iron | DoorLook::Planks | DoorLook::Portcullis | DoorLook::Wall)
    }

    pub fn make(spec: &DoorSpec, [open_w, open_h]: [f32; 2], seed: u64) -> EngineResult<Self> {
        let bites = matches!(spec.opens, DoorOpens::Mimic { .. });
        let mut hang = Hang { w: open_w, h: open_h, blows: spec.blows(), rng: Rng::new(seed), pieces: vec![] };
        match spec.look {
            // Drawn from the shared models.
            DoorLook::Iron | DoorLook::Portcullis => {}
            DoorLook::Planks => hang.planks(bites)?,
            DoorLook::Boards => hang.boards()?,
            DoorLook::Stone => hang.stone()?,
            DoorLook::Roots => hang.roots()?,
            DoorLook::Web => hang.web(silk())?,
            DoorLook::RedWeb => hang.web(red_silk())?,
            DoorLook::Net => hang.net()?,
            DoorLook::Withies => hang.withies()?,
            DoorLook::Wall => return Err(EngineError::InvalidValue("a false wall is made with the wall round it".into())),
        }
        Ok(Self { look: spec.look, open_w, open_h, blows: spec.blows(), bites, pieces: hang.pieces })
    }

    /// The part of a false wall that turns.
    pub fn of_wall(wall: super::false_wall::FalseWall) -> Self {
        let [half, open_h] = wall.skin.open;
        let turns = super::false_wall::FalseWall::turns(&wall.skin);
        let leaf = Piece { mesh: wall.leaf.prepare(), motion: turns, blow: 1, solid: true };
        Self { look: DoorLook::Wall, open_w: half * 2., open_h, blows: 1, bites: false, pieces: vec![leaf] }
    }

    /// The poses of the shared models, for the looks that use them.
    pub fn shared(&self, base: Place) -> Vec<Motion> {
        match self.look {
            DoorLook::Iron => [-1., 1.].map(|side| Motion::leaf(base, self.open_w, self.open_h, side, CELL_DOOR)).into(),
            DoorLook::Portcullis => {
                let shut = super::grille(base, self.open_w + 0.1, self.open_h);
                let mut up = shut;
                up.position.y += RAISE_OPEN_M.max(self.open_h);
                vec![Motion::Slide([shut, up])]
            }
            _ => vec![],
        }
    }
}

struct Hang {
    w: f32,
    h: f32,
    blows: u8,
    rng: Rng,
    pieces: Vec<Piece>,
}

fn still() -> Place {
    Place::new(0., 0., 0.)
}

impl Hang {
    fn add(&mut self, mesh: Mesh, motion: Motion, blow: u8, solid: bool) {
        if mesh.face_count() > 0 {
            self.pieces.push(Piece { mesh: mesh.prepare(), motion, blow, solid });
        }
    }

    /// Which blow moves piece `i` of `n`, the first pieces first.
    fn blow_of(&self, i: usize, n: usize) -> u8 {
        (i * self.blows as usize / n) as u8 + 1
    }

    fn oak(&mut self) -> Color {
        dimmed(rgb(146, 108, 70), self.rng.range([0.62, 1.05]))
    }

    /// One arched leaf of oak boards under three iron straps, hung on -X. The
    /// one that `bites` has its ring in the middle, where no latch would be.
    fn planks(&mut self, bites: bool) -> EngineResult<()> {
        const BOARDS: usize = 8;
        let (half, h) = (self.w * 0.5, self.h);
        let sides = h - ARCH_M;
        let arch = |x: f32| sides + (ARCH_M - 0.05) * (1. - (x / half).powi(2)).max(0.).sqrt();
        let step = self.w / BOARDS as f32;
        let mut wood = Mesh::new();
        for i in 0..BOARDS {
            let x = -half + step * (i as f32 + 0.5);
            let top = arch(x.abs() - step * 0.2);
            let c = Vec3::new(x, top * 0.5 + 0.01, self.rng.range([-0.008, 0.008]));
            let size = Vec3::new(step * 0.5 - 0.006, top * 0.5 - 0.01, 0.045);
            let color = self.oak();
            block(&mut wood, c, AXES, size, color, Dress { chip_m: 0.03, worn: 0.6 }, &mut self.rng)?;
        }
        wooden(&mut wood)?;
        let mut metal = Mesh::new();
        let iron = rgb(IRON[0], IRON[1], IRON[2]);
        for y in [0.42, sides * 0.52, sides - 0.12] {
            for z in [-0.062, 0.062] {
                let strap = Vec3::new(half - 0.03, 0.055, 0.012);
                block(&mut metal, Vec3::new(0., y, z), AXES, strap, iron, Dress { chip_m: 0.012, worn: 0.7 }, &mut self.rng)?;
                for i in 0..BOARDS {
                    let x = -half + step * (i as f32 + 0.5);
                    boss(&mut metal, Vec3::new(x, y + 0.004, z * 1.22), 0.022, dimmed(iron, 1.3))?;
                }
            }
        }
        // Two knobs at the height of a tall man's eyes.
        for x in [-0.42, 0.42] {
            for z in [-0.05, 0.05] {
                boss(&mut metal, Vec3::new(x, sides * 0.78, z), 0.075, dimmed(iron, 1.15))?;
            }
        }
        let ring = if bites { 0. } else { half - 0.28 };
        for z in [-1., 1.] {
            let at = Vec3::new(ring, 1.12, z * 0.085);
            boss(&mut metal, at + Vec3::Y * 0.1, 0.04, iron)?;
            hoop(&mut metal, at, Vec3::X, Vec3::Y, 0.1, 0.024, dimmed(iron, 1.4))?;
        }
        weather::metal().apply_scaled(&mut metal, 1.6)?;
        let motion = if bites {
            // It is gone at once: what stands there then is the mimic itself.
            Motion::Slide([still(), Place::new(0., -8., 0.).with_scale(0.01)])
        } else {
            Motion::Swing { closed: still(), arm: half, angle: -100. }
        };
        self.add(wood, motion, 1, true);
        self.add(metal, motion, 1, false);
        self.tympanum(sides)
    }

    /// The boards that close the arch over the leaf, behind it.
    fn tympanum(&mut self, from: f32) -> EngineResult<()> {
        let mut m = Mesh::new();
        let rows = 3;
        let tall = (self.h - from + 0.04) / rows as f32;
        for i in 0..rows {
            let y = from + tall * (i as f32 + 0.5);
            let color = dimmed(self.oak(), 0.8);
            let z = -0.125 - 0.006 * (i % 2) as f32;
            let size = Vec3::new(self.w * 0.5 + 0.05, tall * 0.5 - 0.004, 0.04);
            block(&mut m, Vec3::new(0., y, z), AXES, size, color, Dress { chip_m: 0.03, worn: 0.5 }, &mut self.rng)?;
        }
        wooden(&mut m)?;
        self.add(m, Motion::Slide([still(); 2]), 0, true);
        Ok(())
    }

    /// Whatever wood was at hand, nailed across: every blow knocks some of it down.
    fn boards(&mut self) -> EngineResult<()> {
        let n = (self.blows as usize * 2).max(6);
        let tall = self.h / n as f32;
        for i in 0..n {
            // From the top, so that nobody climbs over what is left.
            let y = self.h - tall * (i as f32 + 0.5);
            let mut m = Mesh::new();
            let size = Vec3::new(self.w * 0.5 + 0.05, tall * 0.5 * self.rng.range([0.78, 0.96]), 0.03);
            let color = self.oak();
            block(&mut m, Vec3::ZERO, AXES, size, color, Dress { chip_m: 0.05, worn: 0.9 }, &mut self.rng)?;
            wooden(&mut m)?;
            let mut nails = Mesh::new();
            for x in [-1., 1.] {
                let out = Vec3::new(x * (size.x - 0.14), self.rng.range([-0.3, 0.3]) * size.y, 0.03);
                boss(&mut nails, out, 0.018, rgb(IRON[0], IRON[1], IRON[2]))?;
            }
            m.append_translated(&nails, Vec3::ZERO)?;
            let depth = 0.07 * [-1., 0.15, 1.][i % 3];
            let up = Place::new(0., y, depth).with_roll_deg(self.rng.range([-3.5, 3.5]));
            // Flat on the floor before the door, one over the other.
            let lies = Place::new(self.rng.range([-0.25, 0.25]), 0.035 + 0.021 * i as f32, 0.55 + 0.33 * i as f32)
                .with_yaw_deg(self.rng.range([-24., 24.]))
                .with_pitch_deg(90.);
            let blow = self.blow_of(i, n);
            self.add(m, Motion::Slide([up, lies]), blow, false);
        }
        Ok(())
    }

    /// Dressed blocks laid dry. A course goes back into the jambs, half to each side.
    fn stone(&mut self) -> EngineResult<()> {
        let rows = (self.blows as usize * 2).max(6);
        let tall = self.h / rows as f32;
        let half = self.w * 0.5;
        let stone = cut_stone()?;
        for i in 0..rows {
            let y = self.h - tall * (i as f32 + 0.5);
            // The joint in the middle breaks from course to course.
            let joint = half * [0.22, -0.3, 0.05, -0.12][i % 4];
            for side in [-1., 1.] {
                let (from, to) = if side < 0. { (-half - 0.02, joint) } else { (joint, half + 0.02) };
                let mut m = Mesh::new();
                let depth = STONE_HALF_M - 0.012 * (i % 3) as f32 - self.rng.range([0., 0.01]);
                let size = Vec3::new((to - from) * 0.5 - 0.004, tall * 0.5 - 0.004, depth);
                let shade = self.rng.range([0.78, 1.04]);
                let c = dimmed(rgb(128, 122, 114), shade);
                block(&mut m, Vec3::new((from + to) * 0.5, 0., 0.), AXES, size, c, SAWN, &mut self.rng)?;
                stone.apply_scaled(&mut m, 1.1)?;
                let shut = Place::new(0., y, 0.);
                let mut away = shut;
                away.position.x = side * (to - from + 0.01);
                let blow = self.blow_of(i, rows);
                self.add(m, Motion::Slide([shut, away]), blow, false);
            }
        }
        Ok(())
    }

    /// Roots grown across from floor to lintel, thick ones behind thin ones.
    fn roots(&mut self) -> EngineResult<()> {
        let (half, h) = (self.w * 0.5, self.h);
        let n = 15usize.max(self.blows as usize * 5);
        let mut lots: Vec<Mesh> = (0..self.blows).map(|_| Mesh::new()).collect();
        for i in 0..n {
            let layer = i % 3;
            let x = -half + self.w * (i as f32 + 0.5) / n as f32;
            let lean = self.rng.range([-0.7, 0.7]);
            let r = [0.13, 0.085, 0.055][layer] * self.rng.range([0.8, 1.25]);
            let z = [-0.16, 0.02, 0.17][layer];
            let path: [(Vec3, f32); 6] = std::array::from_fn(|k| {
                let t = k as f32 / 5.;
                let wind = (t * 5. + i as f32 * 1.7).sin() * 0.13;
                let at = (x + lean * (t - 0.5) + wind).clamp(-half + 0.02, half - 0.02);
                (Vec3::new(at, -0.2 + (h + 0.4) * t, z + 0.05 * (t * 8. + i as f32).cos()), r * (1.25 - 0.5 * t))
            });
            let color = dimmed(rgb(118, 92, 64), self.rng.range([0.7, 1.05]));
            root(&mut lots[i % self.blows as usize], path, 0.85, color)?;
        }
        let bark = bark()?;
        for (k, mut m) in lots.into_iter().enumerate() {
            bark.apply_triplanar(&mut m)?;
            let gone = Place::new(0., -self.h - 0.7, 0.);
            self.add(m, Motion::Slide([still(), gone]), k as u8 + 1, false);
        }
        Ok(())
    }

    /// Three webs one behind the other, thick enough that nobody walks in.
    fn web(&mut self, color: Color) -> EngineResult<()> {
        let mut m = Mesh::new();
        for (z, turn, torn) in [(-0.09, 0., 0.02), (0., 0.4, 0.1), (0.1, -0.3, 0.05)] {
            let c = Vec3::new(self.rng.range([-0.2, 0.2]), self.h * self.rng.range([0.44, 0.56]), z);
            let (u, v) = (Vec3::X * (self.w * 0.5), Vec3::Y * (self.h * 0.5));
            let tilt = Quat::from_rotation_z(turn);
            web(&mut m, c, [tilt * u, tilt * v], 1.12, torn, &mut self.rng)?;
        }
        m.paint_all(color);
        for i in 0..9 {
            let x = self.w * ((i as f32 + 0.5) / 9. - 0.5);
            let sway = self.rng.range([-0.4, 0.4]);
            root(&mut m, [(Vec3::new(x, -0.02, 0.05), 0.012), (Vec3::new(x + sway * 0.4, self.h * 0.5, -0.03), 0.02), (Vec3::new(x + sway, self.h + 0.05, 0.06), 0.012)], 0., color)?;
        }
        let sunk = Place::new(0., 0.01, 0.25).with_stretch(Vec3::new(1., 0.015, 3.));
        self.add(m, Motion::Slide([still(), sunk]), 1, false);
        Ok(())
    }

    /// A gatherer's net of knotted rope, drawn up under the lintel.
    fn net(&mut self) -> EngineResult<()> {
        let mut m = Mesh::new();
        let (half, h) = (self.w * 0.5, self.h);
        let hang = |x: f32, y: f32| Vec3::new(x, y, 0.09 * (x * 2.1).cos() * (1. - y / h) + 0.02 * (y * 5.).sin());
        let mesh_m = 0.34;
        let (cols, rows) = ((self.w / mesh_m).round() as usize, (h / mesh_m).round() as usize);
        let spot = |i: usize, j: usize| {
            let shift = if j % 2 == 1 { 0.5 } else { 0. };
            let x = (-half + self.w * (i as f32 + shift) / cols as f32).clamp(-half, half);
            hang(x, h * j as f32 / rows as f32 + 0.03)
        };
        let hemp = rgb(168, 138, 92);
        for j in 0..rows {
            for i in 0..=cols {
                let next = if j % 2 == 1 { [i, i + 1] } else { [i.wrapping_sub(1), i] };
                for k in next.into_iter().filter(|&k| k <= cols) {
                    let (a, b) = (spot(i, j), spot(k, j + 1));
                    if a.x.abs() < half - 0.01 || b.x.abs() < half - 0.01 {
                        root(&mut m, [(a, 0.014), (a.lerp(b, 0.5) - Vec3::Y * 0.02, 0.013), (b, 0.014)], 0.3, hemp)?;
                    }
                }
                boss(&mut m, spot(i, j), 0.027, dimmed(hemp, 0.8))?;
            }
        }
        for (a, b) in [(hang(-half, 0.04), hang(half, 0.04)), (hang(-half, h), hang(half, h)), (hang(-half + 0.02, 0.), hang(-half + 0.02, h)), (hang(half - 0.02, 0.), hang(half - 0.02, h))] {
            rope(&mut m, a, b, 0.01, 0.026)?;
        }
        // Gathered under the lintel.
        let up = Place::new(0., h * 0.9, 0.).with_stretch(Vec3::new(1., 0.1, 2.6));
        self.add(m, Motion::Slide([still(), up]), 1, false);
        Ok(())
    }

    /// A woven hurdle, tied shut. Each blow cuts a tie, the last lets it swing.
    fn withies(&mut self) -> EngineResult<()> {
        let (half, h) = (self.w * 0.5, self.h);
        let mut m = Mesh::new();
        let bark_of = |rng: &mut Rng| dimmed(rgb(128, 100, 66), rng.range([0.65, 1.1]));
        const STAKES: usize = 9;
        let stake = |i: usize| -half + 0.07 + (self.w - 0.14) * i as f32 / (STAKES - 1) as f32;
        for i in 0..STAKES {
            let c = bark_of(&mut self.rng);
            let x = stake(i);
            root(&mut m, [(Vec3::new(x, 0.02, 0.), 0.04), (Vec3::new(x + 0.02, h * 0.5, 0.), 0.036), (Vec3::new(x, h - 0.03, 0.), 0.03)], 0.7, c)?;
        }
        let rows = (h / 0.13) as usize;
        for j in 0..rows {
            let y = 0.09 + (h - 0.2) * j as f32 / (rows - 1) as f32;
            let c = bark_of(&mut self.rng);
            let r = self.rng.range([0.02, 0.034]);
            let path: [(Vec3, f32); STAKES] = std::array::from_fn(|i| {
                let over = if (i + j) % 2 == 0 { 0.055 } else { -0.055 };
                (Vec3::new(stake(i), y + self.rng.range([-0.018, 0.018]), over), r)
            });
            root(&mut m, path, 0.5, c)?;
        }
        bark()?.apply_triplanar(&mut m)?;
        self.add(m, Motion::Swing { closed: still(), arm: half, angle: -96. }, self.blows, false);
        // The ties go round the free stake and a peg beside it.
        for k in 0..self.blows {
            let mut tie = Mesh::new();
            for turn in 0..3 {
                let tilt = Vec3::new(1., self.rng.range([-0.25, 0.25]), 0.).normalize();
                let p = Vec3::new(0., 0.045 * (turn as f32 - 1.), 0.);
                hoop(&mut tie, p, tilt, Vec3::Z, 0.13, 0.03, rgb(172, 150, 84))?;
            }
            for side in [-1., 1.] {
                root(&mut tie, [(Vec3::new(0.02 * side, 0., 0.13), 0.013), (Vec3::new(0.09 * side, 0.03, 0.2), 0.011), (Vec3::new(0.15 * side, -0.08, 0.22), 0.006)], 0.2, rgb(160, 136, 76))?;
            }
            let y = h * (0.28 + 0.44 * k as f32 / (self.blows.max(2) - 1) as f32);
            let shut = Place::new(half - 0.1, y, 0.);
            let lies = Place::new(half - 0.35 - 0.2 * k as f32, 0.09, 0.4 + 0.25 * k as f32).with_yaw_deg(40. * k as f32).with_pitch_deg(8.);
            self.add(tie, Motion::Slide([shut, lies]), k + 1, false);
        }
        Ok(())
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    const LOOKS: [DoorLook; 8] =
        [DoorLook::Planks, DoorLook::Boards, DoorLook::Stone, DoorLook::Roots, DoorLook::Web, DoorLook::RedWeb, DoorLook::Net, DoorLook::Withies];

    fn made(look: DoorLook, opens: DoorOpens) -> Leaves {
        let spec = DoorSpec { opens, look, ..DoorSpec::keyed("a".into(), "b".into()) };
        Leaves::make(&spec, [2.7, 3.2], 5).unwrap()
    }

    fn hand(blows: u8) -> DoorOpens {
        DoorOpens::Hand { from: None, blows }
    }

    pub fn ends(mesh: &PreparedMesh) -> (Vec3, Vec3) {
        mesh.built().positions.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)))
    }

    /// Where a piece's corners are at `t`.
    fn reach(p: &Piece, t: f32) -> (Vec3, Vec3) {
        let (lo, hi) = ends(&p.mesh);
        let m = p.motion.at(t).to_matrix();
        (0..8).fold((Vec3::MAX, Vec3::MIN), |(a, b), i| {
            let pick = |bit: usize, x: f32, y: f32| if i >> bit & 1 == 0 { x } else { y };
            let q = m.transform_point3(Vec3::new(pick(0, lo.x, hi.x), pick(1, lo.y, hi.y), pick(2, lo.z, hi.z)));
            (a.min(q), b.max(q))
        })
    }

    #[test]
    #[ignore = "slow: builds whole doors with their textures"]
    fn a_shut_door_fills_its_opening_and_an_open_one_leaves_it() {
        for look in LOOKS {
            let door = made(look, hand(1));
            let moving = || door.pieces.iter().filter(|p| p.blow > 0);
            let (lo, hi) = moving().map(|p| reach(p, 0.)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap();
            assert!(lo.x < -1.2 && hi.x > 1.2 && lo.y < 0.12 && hi.y > 3., "{look:?} is {lo} to {hi}");
            for p in moving() {
                let (lo, hi) = reach(p, 1.);
                // Out of the way of a body walking through the middle.
                let blocks = lo.x < 0.4 && hi.x > -0.4 && lo.y < 1.9 && hi.y > 0.45 && lo.z < 0.2 && hi.z > -0.2;
                assert!(!blocks, "{look:?} still stands in the way: {lo} to {hi}");
            }
        }
    }

    #[test]
    #[ignore = "slow: builds whole doors with their textures"]
    fn every_blow_moves_something() {
        for look in [DoorLook::Boards, DoorLook::Stone, DoorLook::Roots, DoorLook::Withies] {
            for blows in 2..=5 {
                let door = made(look, hand(blows));
                for k in 1..=blows {
                    assert!(door.pieces.iter().any(|p| p.blow == k), "{look:?}: blow {k} of {blows} does nothing");
                }
            }
        }
    }

    #[test]
    #[ignore = "slow: builds whole doors with their textures"]
    fn a_mimic_looks_like_a_door_but_for_its_ring() {
        let count = |opens| made(DoorLook::Planks, opens).pieces.iter().map(|p| ends(&p.mesh)).collect::<Vec<_>>();
        let (door, mimic) = (count(hand(1)), count(DoorOpens::Mimic { from: None }));
        assert_eq!(door, mimic);
    }

    #[test]
    #[ignore = "slow: builds whole doors with their textures"]
    fn every_piece_of_a_door_looks_out() {
        for look in LOOKS {
            for p in made(look, hand(1)).pieces {
                assert!(engine::inside_out::find(p.mesh.built()).is_empty(), "{look:?}");
            }
        }
    }
}
