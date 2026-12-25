//! A jointed rock with a foot, broken shoulder and crown. Its rings may run
//! round either way: a slab finds out by itself which side of a face is out.
//! The grain belongs to the bed, independent of which face is exposed.
use engine::prelude::*;
use solvane_areas::{noise::Rng, recipes::Stone};
use std::borrow::Cow;

pub(crate) struct Slab {
    pub rings: [[Vec3; 6]; 3],
    pub wash: Wash,
    pub grain: Vec3,
    pub metres: Span,
}

/// How many metres of rock one round of its picture covers. Private, so
/// nobody lays a picture too wide: at 13 to 26 metres the ribs on every
/// mountainside were a smear from close by (2026-12-25).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Span(f32);

impl Span {
    /// `share` from 0 (finest) to 1 (broadest), so neighbours differ.
    pub fn new(share: f32) -> Self {
        Self(4.5 + 2.5 * share.clamp(0., 1.))
    }
}

/// How light a slab is beside its neighbours. The picture it wears is the
/// rock's own colour already, so this only varies it a little. Private, so no
/// colour of a rock is laid over a rock's picture: ledge slabs were two to
/// five times darker than the cliff they broke from (2026-12-25).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Light(f32);

impl Light {
    /// `share` from 0 (a little darker) to 1 (the picture as it is).
    pub fn new(share: f32) -> Self {
        Self(0.68 + 0.32 * share.clamp(0., 1.))
    }

    pub fn color(self) -> Color {
        let v = self.0;
        Color {
            r: v,
            g: v,
            b: v,
            a: 1.,
        }
    }
}

/// What the points of a slab carry.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Wash {
    /// It wears a rock's picture, which has the colour.
    Light(Light),
    /// It wears no picture (Engine's plain stone): this is its colour.
    Plain(Color),
}

impl Wash {
    fn color(self) -> Color {
        match self {
            Self::Light(light) => light.color(),
            Self::Plain(color) => color,
        }
    }
}

/// The faces of a slab, by its rings' points: the sides, the foot, the crown.
fn faces() -> impl Iterator<Item = [usize; 4]> {
    let sides = [0, 6].into_iter().flat_map(|start| {
        (0..6).map(move |i| {
            let (a, b) = (start + i, start + (i + 1) % 6);
            [a, b, b + 6, a + 6]
        })
    });
    sides.chain([
        [3, 2, 1, 0],
        [5, 4, 3, 0],
        [12, 13, 14, 15],
        [12, 15, 16, 17],
    ])
}

impl Slab {
    /// Do the rings run the other way round? The room inside, added up over
    /// the faces, is then below zero. A frame whose `right` is mirrored turns
    /// them, and nobody notices while writing one: every ledge's slab was
    /// drawn inside out, a hollow shell one looked into (2026-12-25).
    pub fn mirrored(&self) -> bool {
        let middle = self.rings.iter().flatten().sum::<Vec3>() / 18.;
        let at = |i: usize| self.rings[i / 6][i % 6] - middle;
        faces()
            .map(|[a, b, c, d]| at(a).dot((at(c) - at(a)).cross(at(d) - at(b))))
            .sum::<f32>()
            < 0.
    }

    pub fn draw(&self, mesh: &mut Mesh) -> EngineResult<()> {
        let mirrored = self.mirrored();
        let quad = |mut f: [usize; 4]| -> EngineResult<()> {
            if mirrored {
                f.reverse();
            }
            let p = f.map(|i| self.rings[i / 6][i % 6]);
            // Project the bedding onto each fracture plane. Each slab has
            // its own scale and dip, so joints break up the repeating grain.
            let n = (p[2] - p[0]).cross(p[3] - p[1]).normalize();
            let u = self.grain.cross(n).try_normalize().unwrap_or(Vec3::Z);
            let v = n.cross(u);
            let [a, b, c, d] = p.map(|point| {
                let id = mesh.add_point(point)?;
                mesh.set_point_color(id, self.wash.color())?;
                mesh.set_point_uv(
                    id,
                    [point.dot(u) / self.metres.0, point.dot(v) / self.metres.0],
                )?;
                Ok::<_, EngineError>(id)
            });
            mesh.add_quad(a?, b?, c?, d?)
        };
        faces().try_for_each(quad)
    }
}

/// A broad fracture, a nearly vertical face and a chipped sloping crown.
/// Size measures half-width, full rise and half-depth. The three rings
/// share the same footprint and slip so neighbouring facets meet exactly.
pub(crate) fn split(rng: &mut Rng, foot: Vec3, size: Vec3, drift: Vec3) -> Slab {
    let dip = rng.range([0.09, 0.36]);
    let twist = rng.range([-0.38, 0.38]);
    let toe = rng.range([0.36, 0.8]);
    let heel = rng.range([0.26, 0.81]);
    let shape = [
        (1., 0.),
        (toe, -1.),
        (-heel, -1.),
        (-1., 0.),
        (-0.65, 1.),
        (0.78, 1.),
    ];
    let mut rings = [[Vec3::ZERO; 6]; 3];
    for (i, (u, t)) in shape.into_iter().enumerate() {
        let x = size.x * u;
        let z = size.z * (t + twist * u);
        let offset = Vec3::new(x, 0., z);
        let slope = (x * dip - z * 0.14).clamp(-size.y * 0.17, size.y * 0.17);
        let h = size.y + slope;
        let mid = rng.range([0.62, 0.88]);
        let base = (size.y * 0.08).min(1.7);
        rings[0][i] = foot + offset * 0.91 + Vec3::Y * rng.range([-base, 0.]);
        rings[1][i] = foot + offset + (drift + Vec3::Y * h) * mid;
        rings[2][i] = foot + offset * rng.range([0.54, 0.86]) + drift + Vec3::Y * h;
    }
    Slab {
        rings,
        wash: Wash::Light(Light::new(rng.range([0., 1.]))),
        grain: Vec3::new(-dip, 1., twist * 0.42).normalize(),
        metres: Span::new(rng.range([0., 1.])),
    }
}

/// Open-ground rocks share the same mix in the granite and sandstone
/// palettes; chalk never wears round, so it has no boulder. Shore
/// pebbles, authored rocks and cliff-foot scree have their own shapes.
pub(super) fn loose_stone(roll: u64, stone: Stone) -> &'static str {
    let kinds = match stone {
        Stone::Granite => ["boulder", "block", "slab"],
        Stone::Sandstone => ["sand_boulder", "sand_block", "sand_slab"],
        Stone::Chalk => ["chalk_slab", "chalk_block", "chalk_slab"],
    };
    kinds[match roll % 16 {
        0 => 0,
        1..=8 => 1,
        _ => 2,
    }]
}

/// The blocks and slabs lying at a wall's foot, in the region's stone.
pub(super) fn foot_stone(pick: usize, stone: Stone) -> &'static str {
    let kinds = match stone {
        Stone::Granite => ["block", "slab"],
        Stone::Sandstone => ["sand_block", "sand_slab"],
        Stone::Chalk => ["chalk_block", "chalk_slab"],
    };
    kinds[pick % 2]
}

/// The largest a loose stone of `kind` is laid, as a scale of its model.
/// Chalk is soft and comes down in pieces: nothing of it lies about the
/// size of a house. (Scaled like granite talus, its blocks stood 12 m wide
/// and flat-topped along the ways up, a row of bunkers: the round of views
/// of 2026-12-19.)
pub(super) fn largest(kind: &str) -> f32 {
    if kind.starts_with("chalk_") {
        CHALK_LARGEST
    } else {
        f32::MAX
    }
}

/// A chalk block is at most about 4 m across and a man and a half high.
const CHALK_LARGEST: f32 = 1.5;

/// The small broken stone a tunnel's floor is strewn with, in the region's
/// stone (bedded rock has pieces of its own; granite lies as small blocks).
pub(super) fn rubble_stone(pick: usize, stone: Stone) -> &'static str {
    match stone {
        Stone::Chalk => "chalk_rubble",
        Stone::Sandstone => "sand_rubble",
        Stone::Granite => foot_stone(pick, stone),
    }
}

/// The rock faces loose stone is made in, each at a scale that suits a stone
/// of two metres: what falls from a wall is of the same rock. The first is
/// what a region gets whose walls are of earth or peat.
pub(super) const WALLS: [(&str, f32); 4] = [
    ("granite", 3.0),
    ("basalt_face", 1.0),
    ("bedded_limestone", 3.0),
    ("basalt_marble", 3.0),
];

/// A grey kind of loose stone (`boulder`, `cobble_slab`) as it lies under
/// walls of `set` (recipe `ground.cliff`): the name of its models. Any other
/// kind keeps its name.
pub(super) fn under_walls<'k>(kind: &'k str, set: &str) -> Cow<'k, str> {
    const GREY: [&str; 7] = [
        "boulder",
        "block",
        "slab",
        "spire",
        "cobble_block",
        "cobble_slab",
        super::PEBBLE,
    ];
    let own = WALLS[1..].iter().any(|&(wall, _)| wall == set);
    if own && GREY.contains(&kind) {
        Cow::Owned(format!("{set}/{kind}"))
    } else {
        Cow::Borrowed(kind)
    }
}

/// Is a kind of loose stone a piece of its region's own walls, made in
/// their set (`land::add_fallen`)? Its colour is the wall's, and a region's
/// tint is for the grey shapes.
pub(super) fn of_the_wall(kind: &str) -> bool {
    ["chalk_", "sand_"]
        .iter()
        .any(|stone| kind.starts_with(stone))
        && !kind.ends_with("boulder")
}

#[test]
fn no_chalk_lies_about_the_size_of_a_house() {
    for kind in ["chalk_block", "chalk_slab", "chalk_rubble"] {
        assert!(largest(kind) <= 1.5, "{kind}");
    }
    for kind in ["boulder", "block", "slab", "sand_block"] {
        assert_eq!(largest(kind), f32::MAX, "{kind}");
    }
}

#[test]
fn loose_stone_is_predominantly_broken() {
    for stone in [Stone::Granite, Stone::Sandstone, Stone::Chalk] {
        let rounded = (0..16).filter(|&i| loose_stone(i, stone).ends_with("boulder"));
        assert_eq!(
            rounded.count(),
            usize::from(stone != Stone::Chalk),
            "{stone:?}"
        );
        assert!((0..2).all(|i| !foot_stone(i, stone).ends_with("boulder")));
        assert!((0..2).all(|i| !rubble_stone(i, stone).ends_with("boulder")));
        // Only the bedded rocks break from their own walls, never as a boulder.
        let own = (0..16)
            .filter(|&i| of_the_wall(loose_stone(i, stone)))
            .count();
        assert_eq!(own, [0, 15, 16][stone as usize], "{stone:?}");
    }
}

/// A tint is for stones whose walls have no picture of their own to wear
/// (earth, peat). Laid over the right picture it only spoils the colour:
/// brown boulders lay among the blue-grey cliffs of the Ironspine.
#[test]
fn stones_that_wear_their_walls_rock_are_not_tinted() {
    let mut worn = 0;
    for file in std::fs::read_dir(solvane_base::repo::data().join("world/veridia/biomes")).unwrap()
    {
        let r: solvane_areas::recipes::RegionRecipe =
            solvane_base::files::read_json(&file.unwrap().path()).unwrap();
        let Some(scatter) = &r.scatter else { continue };
        let set = r.ground.cliff.set.as_str();
        if scatter.stone != Stone::Granite || !WALLS.iter().any(|w| w.0 == set) {
            continue;
        }
        worn += 1;
        assert!(
            scatter.rock_tint.is_none(),
            "{}: its stones wear {set}, so rock_tint has to go",
            r.id
        );
        assert_eq!(under_walls("block", set) == "block", set == "granite");
    }
    assert!(worn > 15, "{worn}");
    assert_eq!(under_walls("chalk_block", "basalt_face"), "chalk_block");
}
