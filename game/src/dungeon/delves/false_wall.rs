//! A wall across a hidden passage, a part of which turns on a pin. It is one skin over the whole
//! passage in the very paint of the room's walls (the lining's set, at its size, its courses level
//! with those of the rock beside it), so that nothing but its clues tells it from them.
//!
//! In the door's own frame: its foot in the middle of the floor, +Z the side that looks into the
//! room. The pin stands off the middle: the short end swings out into the room and scrapes the
//! floor, the long one goes back into the passage.
use super::{InfillBox, Motion};
use crate::dungeon::landmarks::hewn::stone_of;
use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::dungeon::{DoorwayFrame, Warren, FALSE_WALL_M};
use solvane_base::rng::name_hash;
use std::collections::BTreeMap;
use std::path::Path;

/// Where the pin stands across the opening.
pub(super) const PIN_X: f32 = -0.55;
/// How far it turns. The long end goes back.
const TURNS_DEG: f32 = 94.;
/// How far past the carved passage the skin goes into the rock.
const INTO_ROCK_M: f32 = 0.9;
const UNDER_FLOOR_M: f32 = 0.4;
/// The skin's facets, about.
const FACET_M: f32 = 0.22;
/// A leaf ends so far over the floor, or it would stick.
const OVER_FLOOR_M: f32 = 0.012;

/// What a lining's walls are painted with.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Paint {
    pub set: String,
    pub tile_m: f32,
    pub tint: [f32; 3],
    /// How far its face stands in and out (m): bare rock more than a built wall.
    rough_m: f32,
}

pub(super) struct Paints(BTreeMap<String, Paint>);

#[derive(Deserialize)]
struct Biome {
    ground: Ground,
}

#[derive(Deserialize)]
struct Ground {
    paint: Option<solvane_areas::data::Paint>,
}

impl Paints {
    /// The paint of every lining. The biome of the Downs carries them all.
    pub fn load(data: &Path) -> EngineResult<Self> {
        let biome: Biome = solvane_base::files::read_json(&data.join("areas/biomes/suncoast_downs.json")).map_err(EngineError::InvalidValue)?;
        let bad = || EngineError::InvalidValue("suncoast_downs.json: no paint under the land".into());
        let paint = biome.ground.paint.ok_or_else(bad)?;
        let natural = paint.under_land.ok_or_else(bad)?.walls;
        let built = paint.linings.into_iter().map(|(name, l)| {
            (name, Paint { set: l.walls.set, tile_m: l.walls.tile_m, tint: l.tint.walls, rough_m: 0.02 })
        });
        let rock = Paint { set: natural.set, tile_m: natural.tile_m, tint: [1.; 3], rough_m: 0.09 };
        Ok(Self(built.chain([("natural".to_owned(), rock)]).collect()))
    }

    pub fn at(&self, w: &Warren, p: [f32; 3]) -> EngineResult<&Paint> {
        self.of(w.lining_at([p[0], p[1] + 1., p[2]]).unwrap_or("natural"))
    }

    pub fn of(&self, lining: &str) -> EngineResult<&Paint> {
        self.0.get(lining).ok_or_else(|| EngineError::InvalidValue(format!("no paint for the lining {lining:?}")))
    }
}

/// The wall as one sees it from either side.
pub(super) struct Skin {
    /// Half the opening's width, and its height.
    pub open: [f32; 2],
    reach: [f32; 2],
    rough_m: f32,
    seed: u64,
    /// How far below the floor the meshes have their origin, so that their courses lie level with
    /// those of the rock.
    pub down: f32,
}

impl Skin {
    pub fn new(frame: &DoorwayFrame, paint: &Paint, id: &str) -> Self {
        let [left, right, lintel] = &frame.infill;
        let floor = floor_of(left);
        let apart = solvane_base::flat::dist(left.center, right.center) * 0.5;
        Self {
            open: [apart - left.half[0], lintel.center[1] - lintel.half[1] - floor],
            reach: [frame.carved_width_m * 0.5 + INTO_ROCK_M, frame.carved_height_m + INTO_ROCK_M],
            rough_m: paint.rough_m,
            seed: name_hash(0, id),
            down: floor.rem_euclid(paint.tile_m),
        }
    }

    /// How far the face at (x, y) stands out from the middle of the wall.
    pub fn face(&self, x: f32, y: f32) -> f32 {
        let [col, row] = [x, y].map(|v| (v / FACET_M).round() as i64);
        let mut roll = engine::rng::SplitMix64::new(self.seed ^ ((col as u64) << 32) ^ (row as u64 & 0xffff_ffff));
        FALSE_WALL_M * 0.5 - self.rough_m * (roll.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// The lines of the facets from `a` to `b`: the same for every part, so that the parts meet
    /// without a gap.
    fn lines([a, b]: [f32; 2]) -> Vec<f32> {
        let between = ((a / FACET_M).ceil() as i32..=(b / FACET_M).floor() as i32).map(|i| i as f32 * FACET_M);
        std::iter::once(a).chain(between.filter(|v| *v > a + 0.02 && *v < b - 0.02)).chain([b]).collect()
    }

    fn point(&self, m: &mut Mesh, at: Vec3, tint: Color) -> EngineResult<PointId> {
        let p = m.add_point(at + Vec3::Y * self.down)?;
        m.set_point_color(p, tint)?;
        Ok(p)
    }

    /// Both faces of a part of the wall, with its edges where `edged` (left, right, below, above).
    fn slab(&self, m: &mut Mesh, x: [f32; 2], y: [f32; 2], edged: [bool; 4], tint: Color) -> EngineResult<()> {
        let (xs, ys) = (Self::lines(x), Self::lines(y));
        let at = |x: f32, y: f32, side: f32| Vec3::new(x, y, side * self.face(x, y));
        for side in [1., -1.] {
            for i in 1..xs.len() {
                for j in 1..ys.len() {
                    let mut q = [(xs[i - 1], ys[j - 1]), (xs[i], ys[j - 1]), (xs[i], ys[j]), (xs[i - 1], ys[j])].map(|(x, y)| at(x, y, side));
                    if side < 0. {
                        q.reverse();
                    }
                    self.quad(m, q, tint)?;
                }
            }
        }
        // An edge runs through the wall, from its face to its back.
        for (k, x) in [(0, x[0]), (1, x[1])].into_iter().filter(|(k, _)| edged[*k]) {
            for j in 1..ys.len() {
                let q = [at(x, ys[j - 1], -1.), at(x, ys[j - 1], 1.), at(x, ys[j], 1.), at(x, ys[j], -1.)];
                self.quad(m, if k == 0 { q } else { [q[3], q[2], q[1], q[0]] }, tint)?;
            }
        }
        for (k, y) in [(2, y[0]), (3, y[1])].into_iter().filter(|(k, _)| edged[*k]) {
            for i in 1..xs.len() {
                let q = [at(xs[i - 1], y, 1.), at(xs[i], y, 1.), at(xs[i], y, -1.), at(xs[i - 1], y, -1.)];
                self.quad(m, if k == 3 { q } else { [q[3], q[2], q[1], q[0]] }, tint)?;
            }
        }
        Ok(())
    }

    fn quad(&self, m: &mut Mesh, q: [Vec3; 4], tint: Color) -> EngineResult<()> {
        let [a, b, c, d] = [self.point(m, q[0], tint)?, self.point(m, q[1], tint)?, self.point(m, q[2], tint)?, self.point(m, q[3], tint)?];
        m.add_quad(a, b, c, d)
    }
}

/// The wall of a hidden passage: what stands, and the part of it that turns.
pub(super) struct FalseWall {
    pub skin: Skin,
    pub stands: Mesh,
    pub leaf: Mesh,
}

fn floor_of(jamb: &InfillBox) -> f32 {
    jamb.center[1] - jamb.half[1] + 0.6
}

impl FalseWall {
    pub fn build(frame: &DoorwayFrame, paint: &Paint, id: &str) -> EngineResult<Self> {
        let mut wall = Self::bare(frame, paint, id)?;
        for m in [&mut wall.stands, &mut wall.leaf] {
            stone_of(&paint.set, paint.tile_m, m)?;
        }
        Ok(wall)
    }

    /// The same without its paint.
    pub fn bare(frame: &DoorwayFrame, paint: &Paint, id: &str) -> EngineResult<Self> {
        let skin = Skin::new(frame, paint, id);
        let tint = Color { r: paint.tint[0], g: paint.tint[1], b: paint.tint[2], a: 1. };
        let ([ho, h], [w, top]) = (skin.open, skin.reach);
        let (mut stands, mut leaf) = (Mesh::new(), Mesh::new());
        // (Its sides are only seen in the opening.)
        skin.slab(&mut stands, [-w, -ho], [-UNDER_FLOOR_M, h], [false, true, false, false], tint)?;
        skin.slab(&mut stands, [ho, w], [-UNDER_FLOOR_M, h], [true, false, false, false], tint)?;
        skin.slab(&mut stands, [-ho, ho], [h, top], [false, false, true, false], tint)?;
        for side in [-1., 1.] {
            let x = if side < 0. { [-w, -ho] } else { [ho, w] };
            skin.slab(&mut stands, x, [h, top], [false; 4], tint)?;
        }
        skin.slab(&mut leaf, [-ho, ho], [OVER_FLOOR_M, h], [true; 4], tint)?;
        Ok(Self { skin, stands, leaf })
    }

    /// How the leaf turns, from the skin's own origin.
    pub fn turns(skin: &Skin) -> Motion {
        Motion::Swing { closed: Place::new(0., -skin.down, 0.), arm: -PIN_X, angle: TURNS_DEG }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall(lining: &str) -> FalseWall {
        let paints = Paints::load(solvane_base::repo::data()).unwrap();
        let frame = DoorwayFrame::fitted([3., 7.3, -2.], 0., 2.7, 3., 4.4, 3.8).thin(FALSE_WALL_M);
        FalseWall::bare(&frame, paints.of(lining).unwrap(), "w").unwrap()
    }

    #[test]
    fn a_false_wall_is_whole_looks_out_and_shows_no_gap() {
        for lining in ["natural", "thornwall_cellars"] {
            let w = wall(lining);
            let [stands, leaf] = [&w.stands, &w.leaf].map(Mesh::build);
            assert!(engine::inside_out::find(&leaf).is_empty(), "{lining}");
            let face = |m: &engine::mesh::BuiltMesh, x: f32| -> Vec<[i32; 2]> {
                let mm = |v: f32| (v * 1000.).round() as i32;
                let mut on: Vec<_> = m.positions.iter().filter(|p| (p.x - x).abs() < 1e-3 && p.z > 0. && p.y - w.skin.down > 0.1 && p.y - w.skin.down < 2.99).map(|p| [mm(p.y), mm(p.z)]).collect();
                on.sort_unstable();
                on.dedup();
                on
            };
            for x in [-1.35, 1.35] {
                assert_eq!(face(&stands, x), face(&leaf, x), "{lining}: the parts do not meet at {x}");
            }
        }
    }

    /// The long end goes back into the passage and leaves a way through.
    #[test]
    fn it_turns_out_of_the_way() {
        let w = wall("thornwall_cellars");
        let turned = FalseWall::turns(&w.skin).at(1.).to_matrix();
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        for p in &w.leaf.build().positions {
            let p = turned.transform_point3(*p);
            (low, high) = (low.min(p), high.max(p));
        }
        assert!(high.x < 0., "it still stands in the way as far as {}", high.x);
        assert!(low.z < -1.7 && (0.7..0.95).contains(&high.z), "from {} to {}", low.z, high.z);
        assert!(low.y.abs() < 0.03, "it hangs {} over the floor", low.y);
    }
}
