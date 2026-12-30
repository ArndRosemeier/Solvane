//! Ada's room: a box of 24 m with every corner rounded, lived in on all six
//! sides, and the glass passage that leads to it from the arch's window. The
//! one description gives the pull, the ground underfoot and what is built.
//! Places here are metres from the middle of the room, along the world's axes.
use engine::{flat::yaw_of, glam::Mat3, prelude::*};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

/// From the middle to each floor (m).
pub const HALF: f32 = 12.;
/// The curves between the floors, as in the arch.
pub const ROUND: f32 = 5.;
/// Half of the level part of a floor.
pub const LEVEL: f32 = HALF - ROUND;
/// Half of a floor's width, measured along the ground to the middle of its curves.
pub const REACH: f32 = LEVEL + ROUND * FRAC_PI_4;

/// Half the width of the passage, and how high its porch stands in the room.
pub const PASSAGE: f32 = 2.4;
pub const PORCH: f32 = 3.4;
/// The passage's bend, and where it begins at the arch's window (x, z).
const BEND: f32 = 6.;
pub(crate) const WINDOW: Vec2 = Vec2::new(-21., HALF + 1. + BEND);
/// Degrees of a curve to one facet of the ground.
const FACETS: usize = 16;

/// One of the six floors: its up, and two ways along it, as somebody
/// standing there with `ahead` before them has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Side {
    pub up: Vec3,
    pub right: Vec3,
    pub ahead: Vec3,
}

impl Side {
    const fn new(up: Vec3, ahead: Vec3) -> Self {
        let right = Vec3::new(
            ahead.y * up.z - ahead.z * up.y,
            ahead.z * up.x - ahead.x * up.z,
            ahead.x * up.y - ahead.y * up.x,
        );
        Self { up, right, ahead }
    }

    /// Where one comes in, hanging from the world's ceiling.
    pub const ENTRANCE: Self = Self::new(Vec3::NEG_Y, Vec3::NEG_Z);
    /// Overhead on the way in: the world's own floor.
    pub const FLOOR: Self = Self::new(Vec3::Y, Vec3::NEG_Z);
    /// Straight ahead on the way in.
    pub const NORTH: Self = Self::new(Vec3::Z, Vec3::Y);
    /// Behind, round the porch.
    pub const SOUTH: Self = Self::new(Vec3::NEG_Z, Vec3::Y);
    pub const WEST: Self = Self::new(Vec3::X, Vec3::Y);
    pub const EAST: Self = Self::new(Vec3::NEG_X, Vec3::Y);
    pub const ALL: [Self; 6] = [
        Self::ENTRANCE,
        Self::FLOOR,
        Self::NORTH,
        Self::SOUTH,
        Self::WEST,
        Self::EAST,
    ];

    /// By its name in the data files.
    pub fn named(name: &str) -> Option<Self> {
        let names = ["entrance", "floor", "north", "south", "west", "east"];
        let k = names.iter().position(|n| *n == name)?;
        Some(Self::ALL[k])
    }

    /// The ground `right` and `ahead` of the floor's middle, measured along
    /// it over the curves, and the up there.
    pub fn at(self, right: f32, ahead: f32) -> (Vec3, Vec3) {
        let bent = |v: f32| {
            let level = v.clamp(-LEVEL, LEVEL);
            (level, ((v - level) / ROUND).tan())
        };
        let ((u, a), (v, b)) = (bent(right), bent(ahead));
        let out = (self.right * a + self.ahead * b - self.up).normalize();
        let core = self.right * u + self.ahead * v - self.up * LEVEL;
        (core + out * ROUND, -out)
    }

    /// How a thing stands there: its top along the up, its front (+Z) turned
    /// `yaw_deg` from `ahead` toward the left.
    pub fn stand(self, right: f32, ahead: f32, yaw_deg: f32) -> (Vec3, Quat) {
        let (at, up) = self.at(right, ahead);
        let level = Quat::from_mat3(&Mat3::from_cols(-self.right, self.up, self.ahead));
        let tilt = Quat::from_rotation_arc(self.up, up);
        (
            at,
            tilt * level * Quat::from_rotation_y(yaw_deg.to_radians()),
        )
    }
}

/// The up at `p`, and how high it is over the ground. `None` outside the
/// room and its passage.
pub fn surface(p: Vec3) -> Option<(Vec3, f32)> {
    let far = p.abs().max_element();
    if in_passage(p, 0.3) {
        return Some((Vec3::NEG_Y, HALF - p.y));
    }
    if far > HALF + 0.5 {
        return None;
    }
    let core = p.clamp(Vec3::splat(-LEVEL), Vec3::splat(LEVEL));
    let out = p - core;
    if let Some(dir) = out.try_normalize() {
        let deep = out.length();
        return (deep < ROUND + 0.5).then_some((-dir, ROUND - deep));
    }
    // Among the furniture's tops and in the air: the nearest floor.
    let side = Side::ALL
        .into_iter()
        .max_by(|a, b| (-p.dot(a.up)).total_cmp(&(-p.dot(b.up))))
        .expect("six sides");
    Some((side.up, HALF + p.dot(side.up)))
}

/// In the passage or under its porch, up to `more` beyond its glass.
pub fn in_passage(p: Vec3, more: f32) -> bool {
    if !(HALF - 4.6..=HALF + 0.5).contains(&p.y) {
        return false;
    }
    let (x, z) = (p.x, p.z);
    let turn = Vec2::new(-BEND, WINDOW.y - BEND);
    if z < turn.y {
        // The porch ends where the level floor begins.
        return x.abs() <= PASSAGE + if z < HALF { 0. } else { more }
            && z >= LEVEL
            && (z >= HALF || p.y >= HALF - PORCH);
    }
    let from = Vec2::new(x, z) - turn;
    let off = if from.x < 0. {
        from.y - BEND
    } else {
        from.length() - BEND
    };
    x >= WINDOW.x && off.abs() <= PASSAGE + more
}

/// Stations of the passage's middle line and its way there, window to porch.
pub fn passage() -> Vec<(Vec2, Vec2)> {
    let turn = Vec2::new(-BEND, WINDOW.y - BEND);
    let mut way = vec![(WINDOW, Vec2::X)];
    way.extend((0..=24).map(|i| {
        let (s, c) = (FRAC_PI_2 * i as f32 / 24.).sin_cos();
        (turn + Vec2::new(s, c) * BEND, Vec2::new(c, -s))
    }));
    way.push((Vec2::new(0., LEVEL), Vec2::NEG_Y));
    way
}

/// Lines across a floor: the level part in `steps`, the curves in facets, and
/// the porch's edges, so that the cut for it follows them.
pub(crate) fn lines() -> Vec<f32> {
    let edge = |i: usize| LEVEL + ROUND * FRAC_PI_4 * i as f32 / FACETS as f32;
    let mut v: Vec<f32> = (1..=FACETS).rev().map(|i| -edge(i)).collect();
    v.extend([-LEVEL, -PASSAGE, 0., PASSAGE]);
    v.extend((0..=FACETS).map(edge));
    // The porch's roof meets the curve of the south side here.
    let roof = LEVEL + ROUND * (FRAC_PI_2 - ((ROUND - PORCH) / ROUND).acos());
    v.push(roof);
    v.sort_by(f32::total_cmp);
    v
}

/// Whether the porch takes this spot of the ground away. The level floor
/// under it stays.
pub fn cut_by_porch(at: Vec3) -> bool {
    at.x.abs() < PASSAGE && at.z > LEVEL + 0.001 && at.y > HALF - PORCH
}

/// The ground of all six sides as one closed skin that looks inward, open
/// only at the porch.
pub fn ground() -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    let lines = lines();
    for side in Side::ALL {
        let rows: Vec<Vec<_>> = lines
            .iter()
            .map(|&v| {
                (lines.iter())
                    .map(|&u| {
                        let (p, up) = side.at(u, v);
                        let id = mesh.add_point(p)?;
                        mesh.set_point_normal(id, up)?;
                        Ok(id)
                    })
                    .collect::<EngineResult<_>>()
            })
            .collect::<EngineResult<_>>()?;
        for j in 1..lines.len() {
            for i in 1..lines.len() {
                let mid = |k: usize| (lines[k - 1] + lines[k]) * 0.5;
                if cut_by_porch(side.at(mid(i), mid(j)).0) {
                    continue;
                }
                mesh.add_quad(
                    rows[j - 1][i - 1],
                    rows[j][i - 1],
                    rows[j][i],
                    rows[j - 1][i],
                )?;
            }
        }
    }
    Ok(mesh)
}

/// The floor of the passage, on through the porch to the room's own.
pub fn passage_floor() -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    let mut last: Option<[_; 2]> = None;
    for (at, way) in passage() {
        let across = Vec2::new(-way.y, way.x) * PASSAGE;
        let mut edge = |p: Vec2| -> EngineResult<_> {
            let id = mesh.add_point(Vec3::new(p.x, HALF, p.y))?;
            mesh.set_point_normal(id, Vec3::NEG_Y)?;
            Ok(id)
        };
        let pair = [edge(at - across)?, edge(at + across)?];
        if let Some([a, b]) = last.replace(pair) {
            mesh.add_quad(a, pair[0], pair[1], b)?;
        }
    }
    Ok(mesh)
}

/// What stops a walker in the passage: its glass on both sides, the glass
/// beside the open window and the porch's roof. Middle, half size and yaw.
pub fn stops() -> Vec<(Vec3, Vec3, f32)> {
    const THICK: f32 = 0.12;
    let mut out = vec![];
    for pair in passage().windows(2) {
        let ((a, u), (b, v)) = (pair[0], pair[1]);
        for sign in [-1., 1.] {
            let side = |w: Vec2| Vec2::new(-w.y, w.x) * sign * (PASSAGE + THICK);
            let (p, q) = (a + side(u), b + side(v));
            let run = q - p;
            let mid = (p + q) * 0.5;
            // A long side of the porch stands in the room only as high as its roof.
            let high = if q.y < HALF { PORCH } else { 4. };
            out.push((
                Vec3::new(mid.x, HALF - high * 0.5, mid.y),
                Vec3::new(THICK, high * 0.5, run.length() * 0.5 + 0.02),
                yaw_of([run.x, run.y]),
            ));
        }
    }
    // Beside the open leaves of the window, and over them.
    for sign in [-1., 1.] {
        out.push((
            Vec3::new(WINDOW.x, HALF - 2., WINDOW.y + sign * 2.42),
            Vec3::new(THICK, 2., 0.86),
            0.,
        ));
    }
    out.push((
        Vec3::new(WINDOW.x, HALF - 3.6, WINDOW.y),
        Vec3::new(THICK, 0.6, 1.6),
        0.,
    ));
    out.push((
        Vec3::new(0., HALF - PORCH - THICK, (HALF + LEVEL) * 0.5),
        Vec3::new(PASSAGE + 2. * THICK, THICK, ROUND * 0.5),
        0.,
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ground_lies_where_the_pull_says_and_looks_inward() -> EngineResult<()> {
        for side in Side::ALL {
            assert!(
                (side.up.cross(side.right) - side.ahead).length() < 1e-6,
                "{side:?}"
            );
            for i in -20..=20 {
                for j in -20..=20 {
                    let (p, up) = side.at(REACH * i as f32 / 20., REACH * j as f32 / 20.);
                    if in_passage(p, 0.3) {
                        continue;
                    }
                    let (n, high) = surface(p + up * 0.9).expect("inside");
                    assert!(
                        n.dot(up) > 0.9999 && (high - 0.9).abs() < 0.001,
                        "{side:?} {i} {j}"
                    );
                    let (at, turn) =
                        side.stand(REACH * i as f32 / 20., REACH * j as f32 / 20., 70.);
                    assert!(at == p && (turn * Vec3::Y).dot(up) > 0.9999);
                }
            }
        }
        for mesh in [ground()?, passage_floor()?] {
            let mesh = mesh.build();
            assert!(engine::inside_out::find(&mesh).is_empty());
        }
        Ok(())
    }

    /// Neighbouring floors meet in the middle of their curve, point by point.
    #[test]
    fn six_floors_join_without_an_edge() {
        let near = |p: Vec3, side: Side| {
            (0..=60).any(|i| {
                let t = REACH * (i as f32 / 30. - 1.);
                [(REACH, t), (-REACH, t), (t, REACH), (t, -REACH)]
                    .into_iter()
                    .any(|(u, v)| side.at(u, v).0.distance(p) < 0.4)
            })
        };
        for side in Side::ALL {
            for t in [-REACH, -5., 0., 3., REACH] {
                let p = side.at(REACH, t).0;
                let others = Side::ALL.into_iter().filter(|s| *s != side);
                assert!(others.into_iter().any(|s| near(p, s)), "{side:?} {t}");
            }
        }
    }
}
