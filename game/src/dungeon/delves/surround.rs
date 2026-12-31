//! The wall round a dungeon's doorway, built the way the place it stands in is
//! built (`data/looks/dungeons/surrounds.json`, by its lining): blocks, bricks,
//! rubble, standing stones, columns, planks, logs, a timber frame, iron plates
//! or roots. The plan's three boxes stay what stops a body, and a core a little
//! smaller than they are is drawn behind it all, so nobody looks through a joint.
//!
//! Everything is made in the doorway's own frame: its foot in the middle of the
//! floor, X across the passage and Z along it.
use super::InfillBox;
use crate::dungeon::landmarks::forms::{beam, boss, dimmed, root};
use crate::dungeon::landmarks::hewn::{axes, block, stone_of, Dress, SPLIT};
use crate::dungeon::weather;
use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::dungeon::{DoorwayFrame, Warren};
use solvane_areas::noise::Rng;
use solvane_base::rng::name_hash;
use std::collections::BTreeMap;
use std::path::Path;

const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
/// How far the core stands back behind the plan's boxes.
const CORE_BACK_M: f32 = 0.09;
/// Nearer the opening the core stands back less: a leaf is pushed 5 cm into it.
const CORE_REVEAL_M: f32 = 0.045;
/// How far past the carved passage it is built up. Beyond that is rock.
const INTO_ROCK_M: f32 = 0.75;
/// How far it goes into the floor.
const UNDER_FLOOR_M: f32 = 0.35;
/// How far a lintel lies on either side.
const BEARING_M: f32 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Build {
    /// Cut blocks in courses under one long lintel.
    Ashlar,
    /// Bricks, with a flat arch of bricks on end over the opening.
    Brick,
    /// Cut blocks, with three frames round the opening, each prouder.
    Stepped,
    /// Broken stones laid dry.
    Rubble,
    /// Two standing stones and a capstone, stones packed beside them.
    Megalith,
    /// Upright columns, and a lintel of columns laid flat.
    Columns,
    /// Boards on ribs, bolted.
    Planks,
    /// Round logs on each other between posts.
    Logs,
    /// Posts, rails and braces with daub or earth between them.
    Timbered,
    /// Iron plates, riveted.
    Plates,
    /// A post frame that roots have grown over.
    Roots,
}

/// How the doorways of one lining are built.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Look {
    pub build: Build,
    /// The texture set of its pieces. What is of wood or iron has its own.
    #[serde(default)]
    of: Option<String>,
    #[serde(default = "two")]
    tile_m: f32,
    /// The set of what is seen between them.
    behind: String,
    /// The light its pieces keep of their set.
    #[serde(default = "plain")]
    tint: [f32; 3],
    /// Another tint, for this share of the pieces.
    #[serde(default)]
    mixed: Option<(f32, [f32; 3])>,
    /// How high its courses are and how long its pieces, m.
    #[serde(default)]
    course_m: Option<[f32; 2]>,
    #[serde(default)]
    long_m: Option<[f32; 2]>,
    #[serde(default)]
    moss: f32,
}

fn two() -> f32 {
    2.
}

fn plain() -> [f32; 3] {
    [1.; 3]
}

/// Every lining's way of building round a door.
pub(super) struct Surrounds(BTreeMap<String, Look>);

impl Surrounds {
    pub fn load(data: &Path) -> EngineResult<Self> {
        let looks: BTreeMap<String, Look> =
            solvane_base::files::read_json(&data.join("looks/dungeons/surrounds.json")).map_err(EngineError::InvalidValue)?;
        for (name, l) in &looks {
            let own = matches!(l.build, Build::Planks | Build::Logs | Build::Timbered | Build::Plates);
            if own == l.of.is_some() {
                return Err(EngineError::InvalidValue(format!("surrounds.json: {name}: {:?} and `of` do not go together", l.build)));
            }
        }
        Ok(Self(looks))
    }

    /// The look of a doorway that stands at `p`.
    pub fn at(&self, w: &Warren, p: [f32; 3]) -> EngineResult<&Look> {
        let lining = w.lining_at([p[0], p[1] + 1., p[2]]).unwrap_or("natural");
        self.0
            .get(lining)
            .ok_or_else(|| EngineError::InvalidValue(format!("surrounds.json: nothing for the lining {lining:?}")))
    }
}

/// A piece of the wall as one sees it from the front.
#[derive(Clone, Copy)]
struct Rect {
    x: [f32; 2],
    y: [f32; 2],
    /// It goes through the whole wall: its end is seen in the opening.
    through: bool,
}

impl Rect {
    fn mid(&self) -> [f32; 2] {
        [(self.x[0] + self.x[1]) * 0.5, (self.y[0] + self.y[1]) * 0.5]
    }
    fn half(&self) -> [f32; 2] {
        [(self.x[1] - self.x[0]) * 0.5, (self.y[1] - self.y[0]) * 0.5]
    }
}

struct Mason<'a> {
    look: &'a Look,
    /// Half the opening's width, and its height.
    open: [f32; 2],
    /// How far to each side and how high it is built up.
    reach: [f32; 2],
    /// Half the wall's thickness.
    deep: f32,
    rng: Rng,
    /// What takes the look's own set, and what is wood or iron.
    own: Mesh,
    wood: Mesh,
    iron: Mesh,
}

/// The doorway's meshes and where they stand.
pub(super) fn build(frame: &DoorwayFrame, look: &Look, id: &str) -> EngineResult<(Vec<Mesh>, Place)> {
    let [left, right, lintel] = &frame.infill;
    let floor = left.center[1] - left.half[1] + 0.6;
    let mid = (Vec3::from_array(left.center) + Vec3::from_array(right.center)) * 0.5;
    let apart = solvane_base::flat::dist(left.center, right.center) * 0.5;
    let open = [apart - left.half[0], lintel.center[1] - lintel.half[1] - floor];
    let outer = [apart + left.half[0], left.center[1] + left.half[1] - floor];
    let mut m = Mason {
        look,
        open,
        reach: [
            (frame.carved_width_m * 0.5 + INTO_ROCK_M).min(outer[0] - 0.05),
            (frame.carved_height_m + INTO_ROCK_M).min(outer[1] - 0.05),
        ],
        deep: left.half[2],
        rng: Rng::new(name_hash(0, id)),
        own: Mesh::new(),
        wood: Mesh::new(),
        iron: Mesh::new(),
    };
    m.raise()?;
    let mut core = core(&frame.infill, mid, floor, left.yaw_deg)?;
    stone_of(&look.behind, 3., &mut core)?;
    m.surface()?;
    let meshes = [core, m.own, m.wood, m.iron].into_iter().filter(|m| m.face_count() > 0).collect();
    Ok((meshes, Place::new(mid.x, floor, mid.z).with_yaw_deg(left.yaw_deg)))
}

/// The walls round a door side by side, 8 m apart, to look at: those of the
/// linings named in `SIGHT_OF` (`galleon,undercroft`), or of all.
pub(crate) fn show(art: &mut crate::towns::landmarks::Art, at: Place) -> EngineResult<()> {
    let looks = Surrounds::load(&crate::game_root().join("../data"))?.0;
    let names: Vec<String> = match engine::env::text("SIGHT_OF") {
        Some(names) => names.split(',').map(str::to_string).collect(),
        None => looks.keys().cloned().collect(),
    };
    for (i, name) in names.iter().enumerate() {
        let look = looks.get(name).ok_or_else(|| EngineError::InvalidValue(format!("no lining {name:?}")))?;
        let x = at.position.x + 8. * i as f32;
        let frame = DoorwayFrame::fitted([x, at.position.y, at.position.z], 0., 2.7, 3.2, 5., 5.);
        let (meshes, stands) = build(&frame, look, name)?;
        for mesh in meshes {
            art.add(mesh, stands);
        }
    }
    Ok(())
}

/// The three boxes, drawn in a little.
fn core(boxes: &[InfillBox; 3], mid: Vec3, floor: f32, yaw_deg: f32) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let dye = rgb(150, 150, 150);
    let [ax, _, _] = axes(yaw_deg);
    for (i, b) in boxes.iter().enumerate() {
        let at = Vec3::from_array(b.center) - mid;
        let mut c = Vec3::new(at.dot(ax), b.center[1] - floor, 0.);
        let mut h = Vec3::from_array(b.half) - Vec3::new(0., 0., CORE_BACK_M);
        if i < 2 {
            // Back from the opening only.
            h.x -= CORE_REVEAL_M * 0.5;
            c.x += CORE_REVEAL_M * 0.5 * c.x.signum();
        } else {
            h.y -= CORE_REVEAL_M * 0.5;
            c.y += CORE_REVEAL_M * 0.5;
            h.z -= 0.012;
        }
        crate::dungeon::add_turned_box(&mut m, c, AXES, h, dye)?;
    }
    Ok(m)
}

impl Mason<'_> {
    fn raise(&mut self) -> EngineResult<()> {
        match self.look.build {
            Build::Ashlar => self.courses([0.36, 0.52], [0.62, 1.15], Dress { chip_m: 0.05, worn: 0.55 }, 0.02),
            Build::Brick => self.bricks(),
            Build::Stepped => self.stepped(),
            Build::Rubble => self.courses([0.2, 0.36], [0.28, 0.62], Dress { chip_m: 0.14, worn: 1. }, 0.055),
            Build::Megalith => self.megalith(),
            Build::Columns => self.columns(),
            Build::Planks => self.planks(),
            Build::Logs => self.logs(),
            Build::Timbered => self.timbered(),
            Build::Plates => self.plates(),
            Build::Roots => self.roots(),
        }
    }

    fn surface(&mut self) -> EngineResult<()> {
        if let Some(set) = &self.look.of {
            stone_of(set, self.look.tile_m, &mut self.own)?;
        }
        if self.wood.face_count() > 0 {
            weather::wood().apply_scaled(&mut self.wood, 2.2)?;
        }
        if self.iron.face_count() > 0 {
            weather::metal().apply_scaled(&mut self.iron, 1.6)?;
        }
        let moss = self.look.moss;
        for m in [&mut self.own, &mut self.wood] {
            if moss > 0. && m.face_count() > 0 {
                m.set_growth(Growth { moss, lichen: moss * 0.6, stains: 0.5 })?;
            }
        }
        Ok(())
    }

    /// The colour of the next piece: no two are quite as light.
    fn dye(&mut self) -> Color {
        let mut by = self.look.tint;
        if let Some((share, other)) = self.look.mixed {
            if self.rng.f32() < share {
                by = other;
            }
        }
        let light = self.rng.range([0.72, 1.12]);
        Color { r: by[0] * light, g: by[1] * light, b: by[2] * light, a: 1. }
    }

    fn oak(&mut self) -> Color {
        let c = self.dye();
        let oak = rgb(150, 116, 82);
        Color { r: oak.r * c.r, g: oak.g * c.g, b: oak.b * c.b, a: 1. }
    }

    fn rust(&mut self) -> Color {
        let c = self.dye();
        let iron = rgb(138, 122, 112);
        Color { r: iron.r * c.r, g: iron.g * c.g, b: iron.b * c.b, a: 1. }
    }

    /// The wall beside and above the opening in courses, a lintel of `beam_m`
    /// left out. `keep` metres beside the opening stay free.
    fn rects(&mut self, course: [f32; 2], long: [f32; 2], beam_m: f32, keep: f32) -> Vec<Rect> {
        let [ho, h] = self.open;
        let [w, top] = self.reach;
        let ho = ho + keep;
        let mut out = vec![];
        let mut bands = vec![(-UNDER_FLOOR_M, h, Some(ho))];
        if beam_m > 0. {
            bands.push((h, h + beam_m, Some(ho + BEARING_M)));
        }
        bands.push((h + beam_m, top, None));
        for (low, high, inner) in bands {
            for y in cuts(&mut self.rng, [low, high], course) {
                match inner {
                    Some(from) => {
                        let spans = cuts(&mut self.rng, [from, w], long);
                        for (i, [a, b]) in spans.into_iter().enumerate() {
                            out.push(Rect { x: [a, b], y, through: i == 0 && low < 0. });
                        }
                        for (i, [a, b]) in cuts(&mut self.rng, [from, w], long).into_iter().enumerate() {
                            out.push(Rect { x: [-b, -a], y, through: i == 0 && low < 0. });
                        }
                    }
                    None => out.extend(cuts(&mut self.rng, [-w, w], long).into_iter().map(|x| Rect { x, y, through: false })),
                }
            }
        }
        out
    }

    /// Lay a stone into both faces of the wall, or one through it. Its joints
    /// are open, and it stands up to `uneven` in or out.
    fn stone(&mut self, r: Rect, dress: Dress, uneven: f32) -> EngineResult<()> {
        const SKIN_M: f32 = 0.2;
        const JOINT_M: f32 = 0.007;
        let ([x, y], [hx, hy]) = (r.mid(), r.half());
        // Broken stones lie as they fit, in no straight beds.
        let wild = uneven > 0.04;
        let turn = if wild { 7.5 } else { uneven * 60. };
        // (A slab with its joints: never so little that its faces cross.)
        let half = [(hx - JOINT_M).max(0.02), (hy - JOINT_M).max(0.02)];
        if r.through {
            // Its end is the side of the opening: it may only stand back there.
            let back = self.rng.range([0., uneven * 0.6]);
            let c = Vec3::new(x + back * x.signum(), y, self.rng.range([-uneven, uneven]) * 0.4);
            let deep = self.deep + self.rng.range([0., uneven]);
            let dye = self.dye();
            // Chipped less than the rest: seen along the passage, broken beds turn into slats with black between them.
            let dress = Dress { chip_m: dress.chip_m * 0.4, ..dress };
            return block(&mut self.own, c, AXES, Vec3::new(half[0], half[1], deep), dye, dress, &mut self.rng);
        }
        for side in [-1., 1.] {
            let out = self.rng.range([-uneven, uneven]);
            let up = if wild { self.rng.range([-0.14, 0.14]) * hy } else { 0. };
            let fat = if wild { [self.rng.range([0.9, 1.16]), self.rng.range([0.86, 1.3])] } else { [1.; 2] };
            let c = Vec3::new(x, y + up, side * (self.deep - SKIN_M * 0.5 + out));
            let mut lie = axes(self.rng.range([-turn, turn]));
            let roll = self.rng.range([-turn, turn]).to_radians();
            lie = [lie[0] * roll.cos() + lie[1] * roll.sin(), lie[1] * roll.cos() - lie[0] * roll.sin(), lie[2]];
            let dye = self.dye();
            block(&mut self.own, c, lie, Vec3::new(half[0] * fat[0], half[1] * fat[1], SKIN_M * 0.5), dye, dress, &mut self.rng)?;
        }
        Ok(())
    }

    fn sizes(&self, course: [f32; 2], long: [f32; 2]) -> ([f32; 2], [f32; 2]) {
        (self.look.course_m.unwrap_or(course), self.look.long_m.unwrap_or(long))
    }

    fn lintel(&mut self, high: f32, proud: f32, bearing: f32, dress: Dress) -> EngineResult<()> {
        let [ho, h] = self.open;
        let dye = self.dye();
        let half = Vec3::new(ho + bearing - 0.012, high * 0.5 - 0.006, self.deep + proud);
        block(&mut self.own, Vec3::new(0., h + high * 0.5, 0.), AXES, half, dye, dress, &mut self.rng)
    }

    fn courses(&mut self, course: [f32; 2], long: [f32; 2], dress: Dress, uneven: f32) -> EngineResult<()> {
        let (course, long) = self.sizes(course, long);
        let beam_m = (course[1] * 1.25).clamp(0.38, 0.95);
        for r in self.rects(course, long, beam_m, 0.) {
            self.stone(r, dress, uneven)?;
        }
        self.lintel(beam_m, uneven + 0.03, BEARING_M, Dress { chip_m: dress.chip_m * 1.2, ..dress })
    }

    fn bricks(&mut self) -> EngineResult<()> {
        let (course, long) = self.sizes([0.145, 0.165], [0.33, 0.4]);
        let ring = 0.46;
        for r in self.rects(course, long, ring, 0.) {
            self.stone(r, Dress { chip_m: 0.022, worn: 0.4 }, 0.011)?;
        }
        // The flat arch: bricks on end that lean out from its middle.
        let [ho, h] = self.open;
        let n = ((ho + BEARING_M) * 2. / 0.15) as i32 | 1;
        let wide = (ho + BEARING_M) * 2. / n as f32;
        for i in 0..n {
            let x = (i as f32 + 0.5) * wide - ho - BEARING_M;
            let lean = (x / (ho + BEARING_M) * 9.).to_radians();
            let along = Vec3::new(lean.sin(), lean.cos(), 0.);
            let lie = [Vec3::new(lean.cos(), -lean.sin(), 0.), along, Vec3::Z];
            let half = Vec3::new(wide * 0.5 - 0.008, ring * 0.5 - 0.02, self.deep + self.rng.range([0.012, 0.045]));
            let dye = self.dye();
            block(&mut self.own, Vec3::new(x, h + ring * 0.5, 0.), lie, half, dye, Dress { chip_m: 0.022, worn: 0.5 }, &mut self.rng)?;
        }
        Ok(())
    }

    fn stepped(&mut self) -> EngineResult<()> {
        const STEPS: [(f32, f32); 3] = [(0.2, 0.05), (0.19, 0.1), (0.2, 0.16)];
        let broad: f32 = STEPS.iter().map(|s| s.0).sum();
        let (course, long) = self.sizes([0.5, 0.72], [0.8, 1.5]);
        let [ho, h] = self.open;
        for mut r in self.rects(course, long, broad, broad) {
            // (The frames stand between these and the opening.)
            r.through = false;
            self.stone(r, Dress { chip_m: 0.045, worn: 0.5 }, 0.012)?;
        }
        let dress = Dress { chip_m: 0.035, worn: 0.6 };
        let mut from = 0.;
        for (wide, proud) in STEPS {
            let deep = self.deep + proud;
            for side in [-1., 1.] {
                let x = side * (ho + from + wide * 0.5);
                for [a, b] in cuts(&mut self.rng, [-UNDER_FLOOR_M, h + from], [0.7, 1.3]) {
                    let dye = self.dye();
                    let half = Vec3::new(wide * 0.5 - 0.004, (b - a) * 0.5 - 0.006, deep - self.rng.range([0., 0.012]));
                    block(&mut self.own, Vec3::new(x, (a + b) * 0.5, 0.), AXES, half, dye, dress, &mut self.rng)?;
                }
            }
            let reach = ho + from + wide;
            for [a, b] in cuts(&mut self.rng, [-reach, reach], [1., 1.9]) {
                let dye = self.dye();
                let half = Vec3::new((b - a) * 0.5 - 0.006, wide * 0.5 - 0.004, deep + self.rng.range([0.002, 0.014]));
                block(&mut self.own, Vec3::new((a + b) * 0.5, h + from + wide * 0.5, 0.), AXES, half, dye, dress, &mut self.rng)?;
            }
            from += wide;
        }
        // The frames' last step ends short of where the courses' lintel would.
        for side in [-1., 1.] {
            let [a, b] = [ho + broad, ho + broad + BEARING_M];
            let x = if side < 0. { [-b, -a] } else { [a, b] };
            self.stone(Rect { x, y: [h, h + broad], through: false }, dress, 0.012)?;
        }
        Ok(())
    }

    fn megalith(&mut self) -> EngineResult<()> {
        let [ho, h] = self.open;
        let (course, long) = self.sizes([0.24, 0.42], [0.35, 0.8]);
        let wide = [self.rng.range([0.8, 1.1]), self.rng.range([0.8, 1.1])];
        let cap = self.rng.range([0.8, 1.05]);
        let rough = Dress { chip_m: 0.14, worn: 0.95 };
        for r in self.rects(course, long, cap, 0.) {
            // Packed beside the standing stones, never in their place.
            let ([x, y], side) = (r.mid(), usize::from(r.mid()[0] > 0.));
            let near = x.abs() - r.half()[0] < ho + wide[side] - 0.12;
            let under = y < h + cap;
            if (near && y < h) || (under && y > h && x.abs() - r.half()[0] < ho + 0.75) {
                let x = [ho + wide[side] - 0.12, r.x[0].abs().max(r.x[1].abs())];
                if y > h || x[1] - x[0] < 0.12 {
                    continue;
                }
                let x = if side == 0 { [-x[1], -x[0]] } else { x };
                self.stone(Rect { x, through: false, ..r }, rough, 0.05)?;
                continue;
            }
            self.stone(Rect { through: false, ..r }, rough, 0.05)?;
        }
        for (side, wide) in [(-1., wide[0]), (1., wide[1])] {
            let dye = self.dye();
            let half = Vec3::new(wide * 0.5, (h + UNDER_FLOOR_M) * 0.5, self.deep + self.rng.range([0.06, 0.12]));
            let c = Vec3::new(side * (ho + wide * 0.5), (h - UNDER_FLOOR_M) * 0.5, 0.);
            block(&mut self.own, c, AXES, half, dye, SPLIT, &mut self.rng)?;
        }
        self.lintel(cap, 0.15, 0.85, SPLIT)
    }

    /// A six-sided column from `a` to `b`, `r` from its axis to an edge.
    fn column(&mut self, a: Vec3, b: Vec3, r: f32) -> EngineResult<()> {
        let way = (b - a).normalize();
        let across = if way.y.abs() > 0.5 { Vec3::X } else { Vec3::Y };
        let other = way.cross(across);
        let turn = self.rng.range([0., 1.]);
        let ring = |at: Vec3, r: f32| -> [Vec3; 6] {
            std::array::from_fn(|i| {
                let t = (i as f32 + turn) * std::f32::consts::TAU / 6.;
                at + across * (t.cos() * r) + other * (t.sin() * r)
            })
        };
        let bevel = r * 0.18;
        let rings = [ring(a, r - bevel), ring(a + way * bevel, r), ring(b - way * bevel, r), ring(b, r - bevel)];
        let dye = self.dye();
        let m = &mut self.own;
        // Every face has points of its own: the edges stay sharp.
        let mut face = |points: &[Vec3], dye: Color| -> EngineResult<()> {
            let ids = points
                .iter()
                .map(|p| {
                    let id = m.add_point(*p)?;
                    m.set_point_color(id, dye)?;
                    Ok(id)
                })
                .collect::<EngineResult<Vec<_>>>()?;
            for i in 1..ids.len() - 1 {
                m.add_triangle(ids[0], ids[i], ids[i + 1])?;
            }
            Ok(())
        };
        for pair in rings.windows(2) {
            for i in 0..6 {
                let j = (i + 1) % 6;
                face(&[pair[0][i], pair[0][j], pair[1][j], pair[1][i]], dimmed(dye, 0.86 + 0.05 * (i % 4) as f32))?;
            }
        }
        let mut foot = rings[0];
        foot.reverse();
        face(&foot, dye)?;
        face(&rings[3], dye)
    }

    fn columns(&mut self) -> EngineResult<()> {
        let [ho, h] = self.open;
        let [w, top] = self.reach;
        let r = 0.17;
        let step = r * 1.72;
        let beam_m = r * 3.6;
        let mut x = ho + r;
        let mut first = true;
        while x < w {
            for side in [-1., 1.] {
                let rows = if first { 5 } else { 2 };
                for k in 0..rows {
                    let z = -self.deep + r * 0.75 + (2. * self.deep - r * 1.5) * k as f32 / (rows - 1) as f32;
                    let at = Vec3::new(side * x, 0., z + self.rng.range([-0.05, 0.05]));
                    let end = if x < ho + BEARING_M { h } else { top };
                    // Some broke off lower: another stands on the break.
                    let snap = self.rng.range([0.8, end - 0.6]);
                    let (thick, thin) = (r * self.rng.range([0.96, 1.08]), r * self.rng.range([0.88, 0.97]));
                    self.column(at - Vec3::Y * UNDER_FLOOR_M, at + Vec3::Y * snap, thick)?;
                    let on = at + Vec3::new(self.rng.range([0., 0.03]) * side, snap - 0.004, self.rng.range([-0.03, 0.03]));
                    let short = self.rng.range([0., 0.02]);
                    self.column(on, Vec3::new(on.x, end - short, on.z), thin)?;
                }
            }
            first = false;
            x += step;
        }
        // Columns laid across the opening, then short ones up to the roof.
        for (row, y) in [h + r * 0.92, h + r * 2.66].into_iter().enumerate() {
            for k in 0..4 {
                let z = -self.deep + r * 0.7 + (2. * self.deep - r * 1.4) * k as f32 / 3.;
                let reach = ho + BEARING_M - 0.05 + self.rng.range([-0.06, 0.06]);
                self.column(Vec3::new(-reach, y, z), Vec3::new(reach, y, z), r * (1.02 - 0.03 * row as f32))?;
            }
        }
        let n = ((ho + BEARING_M) * 2. / step) as i32;
        for i in 0..=n {
            let x = -ho - BEARING_M + (ho + BEARING_M) * 2. * i as f32 / n as f32;
            for side in [-1., 1.] {
                let at = Vec3::new(x, h + beam_m - 0.06, side * (self.deep - r * 0.75 + self.rng.range([-0.05, 0.05])));
                let (short, thick) = (self.rng.range([0., 0.3]), r * self.rng.range([0.9, 1.05]));
                self.column(at, Vec3::new(x, top - short, at.z), thick)?;
            }
        }
        Ok(())
    }

    /// Squared posts at the corners of the opening and beams over it, `size` thick.
    fn post_frame(&mut self, size: f32) -> EngineResult<()> {
        let [ho, h] = self.open;
        let z = self.deep - size * 0.5 + 0.05;
        for side in [-1., 1.] {
            for z in [-z, z] {
                let x = side * (ho + size * 0.5);
                let dye = self.oak();
                beam(&mut self.wood, Vec3::new(x, -UNDER_FLOOR_M, z), Vec3::new(x, h, z), size, dye)?;
            }
            // Boards on the side of the opening, between the posts.
            let clear = z * 2. - size;
            for i in 0..3 {
                let at = Vec3::new(side * (ho + 0.035), (h - UNDER_FLOOR_M) * 0.5, clear * (i as f32 - 1.) / 3.);
                let half = Vec3::new(0.03 - 0.003 * i as f32, (h + UNDER_FLOOR_M) * 0.5 - 0.01, clear / 6. - 0.006);
                let dye = self.oak();
                block(&mut self.wood, at, AXES, half, dye, Dress { chip_m: 0.02, worn: 0.5 }, &mut self.rng)?;
            }
        }
        for i in 0..4 {
            let z = (z + 0.012) * (i as f32 / 1.5 - 1.);
            let reach = ho + BEARING_M + self.rng.range([-0.05, 0.05]);
            let dye = self.oak();
            let y = h + size * 0.55;
            beam(&mut self.wood, Vec3::new(-reach, y, z), Vec3::new(reach, y + self.rng.range([-0.01, 0.01]), z), size * 1.1, dye)?;
        }
        Ok(())
    }

    fn bolt(&mut self, at: Vec3, r: f32) -> EngineResult<()> {
        let dye = dimmed(self.rust(), 1.15);
        boss(&mut self.iron, at, r, dye)
    }

    fn planks(&mut self) -> EngineResult<()> {
        const POST_M: f32 = 0.24;
        let (course, long) = self.sizes([0.2, 0.3], [1.3, 2.4]);
        let [ho, _] = self.open;
        for r in self.rects(course, long, POST_M * 1.1, POST_M * 0.8) {
            let ([x, y], [hx, hy]) = (r.mid(), r.half());
            for side in [-1., 1.] {
                let z = side * (self.deep - 0.05 + self.rng.range([-0.012, 0.012]));
                let tip = self.rng.range([-0.7, 0.7]).to_radians();
                let lie = [Vec3::new(tip.cos(), tip.sin(), 0.), Vec3::new(-tip.sin(), tip.cos(), 0.), Vec3::Z];
                let half = Vec3::new(hx - 0.006, hy - 0.006, 0.045);
                let dye = self.oak();
                block(&mut self.wood, Vec3::new(x, y, z), lie, half, dye, Dress { chip_m: 0.022, worn: 0.7 }, &mut self.rng)?;
                for end in [-1., 1.] {
                    self.bolt(Vec3::new(x + end * (hx - 0.07), y, z + side * 0.043), 0.019)?;
                }
            }
        }
        // Ribs over them.
        let [w, top] = self.reach;
        let mut x = ho + 0.95;
        while x < w {
            for (sx, sz) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
                let at = Vec3::new(sx * x, 0., sz * (self.deep + 0.03));
                let dye = dimmed(self.oak(), 0.85);
                beam(&mut self.wood, at - Vec3::Y * UNDER_FLOOR_M, at + Vec3::Y * top, 0.17, dye)?;
                for k in 0..5 {
                    self.bolt(at + Vec3::new(0., 0.45 + 1.05 * k as f32, sz * 0.082), 0.03)?;
                }
            }
            x += 1.15;
        }
        self.post_frame(POST_M)
    }

    fn log(&mut self, a: Vec3, b: Vec3, r: f32) -> EngineResult<()> {
        let dye = self.oak();
        let path: [(Vec3, f32); 4] = std::array::from_fn(|i| {
            let t = i as f32 / 3.;
            (a.lerp(b, t), r * self.rng.range([0.93, 1.04]))
        });
        let mut trunk = Mesh::new();
        root(&mut trunk, path, 0.4 + self.look.moss * 0.5, dye)?;
        trunk.smooth_normals(65.);
        self.wood.append_translated(&trunk, Vec3::ZERO)
    }

    fn logs(&mut self) -> EngineResult<()> {
        let [ho, h] = self.open;
        let [w, top] = self.reach;
        let r = self.look.course_m.map_or(0.17, |c| c[0] * 0.5);
        for face in [-1., 1.] {
            let z = face * (self.deep - r * 0.8);
            let mut y = -r;
            while y < top {
                let thick = r * self.rng.range([0.9, 1.12]);
                let sag = self.rng.range([-0.02, 0.02]);
                if y + r < h + r * 2. {
                    for side in [-1., 1.] {
                        let (a, b) = (Vec3::new(side * (ho + 0.12), y + sag, z), Vec3::new(side * (w - self.rng.range([0., 0.1])), y - sag, z));
                        self.log(a, b, thick)?;
                    }
                } else {
                    self.log(Vec3::new(-w, y + sag, z), Vec3::new(w, y - sag, z), thick)?;
                }
                y += r * 1.86;
            }
        }
        // Posts all along the side of the opening, and logs over it.
        let n = 4;
        for i in 0..n {
            let z = (self.deep - r * 0.6) * (i as f32 * 2. / (n - 1) as f32 - 1.);
            for side in [-1., 1.] {
                let at = Vec3::new(side * (ho + r * 1.12), 0., z);
                self.log(at - Vec3::Y * UNDER_FLOOR_M, at + Vec3::Y * (h + 0.05), r * 1.08)?;
            }
            let reach = ho + BEARING_M + self.rng.range([-0.02, 0.12]);
            self.log(Vec3::new(-reach, h + r * 1.2, z), Vec3::new(reach, h + r * 1.2, z), r * 1.15)?;
        }
        Ok(())
    }

    fn timbered(&mut self) -> EngineResult<()> {
        const POST_M: f32 = 0.27;
        let [ho, h] = self.open;
        let [w, top] = self.reach;
        let half = 0.1;
        let z = self.deep - 0.05;
        for face in [-1., 1.] {
            for side in [-1., 1.] {
                let mut from = ho + POST_M;
                while from < w {
                    let to = from + self.rng.range([0.95, 1.2]);
                    let post = |x: f32, y: f32| Vec3::new(side * x, y, face * z);
                    let dye = self.oak();
                    beam(&mut self.wood, post(to, -UNDER_FLOOR_M), post(to, top), half * 2., dye)?;
                    // Rails, and a brace that leans the other way each storey.
                    for (k, y) in [0.12, h * 0.5, h].into_iter().enumerate() {
                        let y = y + self.rng.range([-0.05, 0.05]);
                        let dye = self.oak();
                        let back = Vec3::Z * face * 0.012 * (k + 1) as f32;
                        beam(&mut self.wood, post(from, y) - back, post(to, y) - back, half * 1.7, dye)?;
                    }
                    for (k, low) in [0.2, h * 0.5 + 0.1].into_iter().enumerate() {
                        let high = low + h * 0.5 - 0.25;
                        let [a, b] = if k == 0 { [from, to] } else { [to, from] };
                        let dye = self.oak();
                        let back = Vec3::Z * face * 0.05;
                        beam(&mut self.wood, post(a, low) - back, post(b, high) - back, half * 1.4, dye)?;
                    }
                    from = to;
                }
            }
            // Short studs over the lintel.
            for i in 0..5 {
                let x = (ho + 0.1) * (i as f32 * 0.5 - 1.);
                let dye = self.oak();
                let at = Vec3::new(x, h + POST_M, face * (z - 0.02));
                beam(&mut self.wood, at, Vec3::new(x, top, at.z), half * 1.6, dye)?;
            }
        }
        self.post_frame(POST_M)
    }

    fn plates(&mut self) -> EngineResult<()> {
        const RIM_M: f32 = 0.2;
        let (course, long) = self.sizes([0.7, 1.05], [0.8, 1.3]);
        let (mut row, mut column, mut last) = (0, 0, f32::MIN);
        for r in self.rects(course, long, RIM_M, RIM_M) {
            if r.y[0] != last {
                (row, column, last) = (row + 1, 0, r.y[0]);
            }
            column += 1;
            // Every plate laps over its neighbours, so no two beside each other lie as deep.
            let set_in = 0.026 * (row % 2) as f32 + 0.013 * (column % 2) as f32;
            let ([x, y], [hx, hy]) = (r.mid(), r.half());
            for side in [-1., 1.] {
                let z = side * (self.deep - 0.012 - set_in + self.rng.range([-0.002, 0.002]));
                let half = Vec3::new(hx + 0.025, hy + 0.025 - 0.006 * (column % 2) as f32, 0.016);
                let dye = self.rust();
                block(&mut self.iron, Vec3::new(x, y, z), AXES, half, dye, Dress { chip_m: 0.014, worn: 0.5 }, &mut self.rng)?;
                // A strap over the seam below it and the one beside it, riveted.
                let front = side * (self.deep + 0.012);
                let dress = Dress { chip_m: 0.01, worn: 0.5 };
                let dye = dimmed(self.rust(), 0.72);
                let low = Vec3::new(x, r.y[0], front + side * 0.004);
                block(&mut self.iron, low, AXES, Vec3::new(hx + 0.004, 0.055, 0.012 + 0.001 * (column % 2) as f32), dye, dress, &mut self.rng)?;
                let beside = Vec3::new(r.x[0], y, front);
                block(&mut self.iron, beside, AXES, Vec3::new(0.05, hy - 0.05, 0.01), dimmed(dye, 1.12), dress, &mut self.rng)?;
                let n = (hx * 2. / 0.22) as i32;
                for i in 0..n {
                    let along = ((i as f32 + 0.5) / n as f32 * 2. - 1.) * hx;
                    self.bolt(low + Vec3::new(along, 0., side * 0.012), 0.028)?;
                }
                let n = (hy * 2. / 0.22) as i32;
                for i in 1..n {
                    let along = (i as f32 / n as f32 * 2. - 1.) * hy;
                    self.bolt(beside + Vec3::new(0., along, side * 0.01), 0.026)?;
                }
            }
        }
        // A frame of thick iron round the opening, bolted.
        let [ho, h] = self.open;
        let deep = self.deep + 0.05;
        for side in [-1., 1.] {
            let dye = self.rust();
            let at = Vec3::new(side * (ho + RIM_M * 0.5), (h - UNDER_FLOOR_M) * 0.5, 0.);
            let half = Vec3::new(RIM_M * 0.5, (h + UNDER_FLOOR_M) * 0.5 - 0.004, deep);
            block(&mut self.iron, at, AXES, half, dye, Dress { chip_m: 0.03, worn: 0.8 }, &mut self.rng)?;
            for (k, face) in (0..14).map(|i| (i / 2, if i % 2 == 0 { -1. } else { 1. })) {
                self.bolt(Vec3::new(at.x, 0.25 + 0.44 * k as f32, face * deep), 0.034)?;
            }
        }
        let dye = self.rust();
        let half = Vec3::new(ho + BEARING_M - 0.01, RIM_M * 0.5, deep + 0.015);
        block(&mut self.iron, Vec3::new(0., h + RIM_M * 0.5, 0.), AXES, half, dye, Dress { chip_m: 0.03, worn: 0.8 }, &mut self.rng)?;
        for i in 0..9 {
            for face in [-1., 1.] {
                let x = (ho + BEARING_M - 0.12) * (i as f32 / 4. - 1.);
                self.bolt(Vec3::new(x, h + RIM_M * 0.5, face * (deep + 0.015)), 0.034)?;
            }
        }
        Ok(())
    }

    fn roots(&mut self) -> EngineResult<()> {
        let [ho, h] = self.open;
        let [w, top] = self.reach;
        self.post_frame(0.26)?;
        for face in [-1., 1.] {
            for side in [-1., 1.] {
                for i in 0..7 {
                    // Up from the floor beside the posts, over the lintel, up into the roof.
                    let foot = ho + 0.3 + (w - ho - 0.3) * (i as f32 + self.rng.f32() * 0.8) / 7.;
                    let thick = self.rng.range([0.05, 0.14]);
                    let over = self.rng.range([0.1, 1.]);
                    let path: [(Vec3, f32); 6] = std::array::from_fn(|k| {
                        let t = k as f32 / 5.;
                        let y = -0.3 + (top + 0.3) * t;
                        let lean = if y > h + 0.2 { foot * (1. - 0.75 * over * (y - h) / (top - h)) } else { foot };
                        let sway = self.rng.range([-0.16, 0.16]);
                        let x = if y < h + 0.25 { (lean + sway).max(ho + thick + 0.1) } else { lean + sway };
                        let z = self.deep - 0.02 + self.rng.range([-0.06, 0.07]);
                        (Vec3::new(side * x, y, face * z), thick * (1.25 - 0.6 * t))
                    });
                    let dye = self.dye();
                    root(&mut self.own, path, 0.7, dye)?;
                }
                // Thin ones that hang over the lintel's face.
                for _ in 0..4 {
                    let x = self.rng.range([0.1, ho]);
                    let path: [(Vec3, f32); 5] = std::array::from_fn(|k| {
                        let t = k as f32 / 4.;
                        let y = top - (top - h - 0.12) * t;
                        let at = x + self.rng.range([-0.12, 0.12]);
                        (Vec3::new(side * at, y, face * (self.deep + 0.03 + self.rng.range([0., 0.05]))), 0.045 * (1.2 - 0.8 * t))
                    });
                    let dye = self.dye();
                    root(&mut self.own, path, 0.5, dye)?;
                }
            }
        }
        Ok(())
    }
}

/// `span` cut into parts about `size` long, none of them a sliver.
fn cuts(rng: &mut Rng, [low, high]: [f32; 2], size: [f32; 2]) -> Vec<[f32; 2]> {
    let mut out = vec![];
    let mut at = low;
    while high - at > 1e-3 {
        let mut next = at + rng.range(size);
        if high - next < size[0] * 0.6 {
            next = high;
        }
        out.push([at, next]);
        at = next;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> DoorwayFrame {
        DoorwayFrame::fitted([0., 0., 0.], 0., 2.7, 3.2, 5., 5.)
    }

    fn data() -> &'static Path {
        solvane_base::repo::data()
    }

    /// Its own pieces, bare of their textures.
    fn bare(look: &Look, seed: u64) -> [Mesh; 3] {
        let mut m = Mason {
            look,
            open: [1.35, 3.2],
            reach: [3.25, 5.75],
            deep: 0.6,
            rng: Rng::new(seed),
            own: Mesh::new(),
            wood: Mesh::new(),
            iron: Mesh::new(),
        };
        m.raise().unwrap();
        [m.own, m.wood, m.iron]
    }

    #[test]
    fn every_lining_has_a_way_to_build_round_a_door() {
        let looks = Surrounds::load(&data()).unwrap().0;
        let stones: BTreeMap<String, [u8; 3]> = solvane_base::files::read_json(&data().join("looks/dungeons/stones.json")).unwrap();
        assert!(looks.keys().eq(stones.keys()), "surrounds.json and stones.json name different linings");
        for (name, look) in &looks {
            for set in look.of.iter().chain([&look.behind]) {
                assert!(crate::land::textures_dir().join(set).is_dir(), "{name}: no texture set {set}");
            }
            // What it was before: one brown wall round every door.
            let alike: Vec<_> = looks.iter().filter(|(other, l)| *other != name && *l == look).map(|l| l.0).collect();
            assert!(alike.is_empty(), "{name} is built like {alike:?}");
        }
    }

    /// Looked at in one build of each kind: its faces look out, nothing hangs into
    /// the opening, and nothing stands far out of the wall that stops a body.
    #[test]
    #[ignore = "slow: builds a doorway of every kind and looks at each face"]
    fn every_doorway_looks_out_and_leaves_the_way_open() {
        for (name, look) in &Surrounds::load(&data()).unwrap().0 {
            let mut triangles = 0;
            for mesh in bare(look, name_hash(0, name)) {
                if mesh.face_count() == 0 {
                    continue;
                }
                triangles += mesh.face_count();
                let built = mesh.build();
                let inside = engine::inside_out::find(&built);
                assert!(inside.is_empty(), "{name}: {} faces look in: {:?}", inside.len(), inside.first());
                for p in &built.positions {
                    assert!(p.z.abs() < 0.6 + 0.23, "{name}: {p} stands out of the wall");
                    let into = (1.35 - p.x.abs()).min(3.2 - p.y);
                    assert!(into < 0.045 || p.y < 0.02, "{name}: {p} hangs {into} m into the opening");
                }
            }
            println!("{name:20} {:?}: {triangles} triangles", look.build);
            assert!(triangles < 60_000, "{name}: {triangles} triangles round one door");
        }
    }

    #[test]
    #[ignore = "slow: compares every face of a doorway of each kind with its neighbours"]
    fn no_doorway_flickers() {
        let mut bad = vec![];
        for (name, look) in &Surrounds::load(&data()).unwrap().0 {
            let (meshes, at) = build(&frame(), look, name).unwrap();
            let mut scan = engine::zfight::ZFightCheck::new();
            for (i, m) in meshes.iter().enumerate() {
                scan.add(format!("{name} {i}"), m, at);
            }
            let found = scan.run();
            if !found.is_clean() {
                bad.push(format!("{name}: {}", found.summary(4)));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
