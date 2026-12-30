//! Ada's room: a box of 24 m with every corner rounded, lived in on all six
//! sides, and the glass passage that leads to it from the arch's window. The
//! one description gives the pull, the ground underfoot and what is built.
//! Places here are metres from the middle of the room, along the world's axes.
use engine::{flat::yaw_of, prelude::*};
pub use engine::walk_surface::RoomSide as Side;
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

/// The room without its passage, about its own middle.
pub const ROOM: RoundedRoom = RoundedRoom {
    middle: Vec3::ZERO,
    half: Vec3::splat(HALF),
    round: ROUND,
};

/// Where one comes in, hanging from the world's ceiling. The world's own
/// floor is overhead then, the north side straight ahead, the south side
/// behind, round the porch.
pub const ENTRANCE: Side = Side::CEILING;

/// The six sides by their names in the data files.
pub const SIDES: [(&str, Side); 6] = [
    ("entrance", ENTRANCE),
    ("floor", Side::FLOOR),
    ("north", Side::NORTH),
    ("south", Side::SOUTH),
    ("west", Side::WEST),
    ("east", Side::EAST),
];

pub fn side_named(name: &str) -> Option<Side> {
    SIDES.into_iter().find(|(n, _)| *n == name).map(|(_, side)| side)
}

/// The up at `p`, and how high it is over the ground. `None` outside the
/// room and its passage.
pub fn underfoot(p: Vec3) -> Option<Underfoot> {
    if in_passage(p, 0.3) {
        return Some(Underfoot {
            up: Vec3::NEG_Y,
            high: HALF - p.y,
        });
    }
    ROOM.underfoot(p)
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
    for (_, side) in SIDES {
        let rows: Vec<Vec<_>> = lines
            .iter()
            .map(|&v| {
                (lines.iter())
                    .map(|&u| {
                        let (p, up) = ROOM.at(side, u, v);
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
                if cut_by_porch(ROOM.at(side, mid(i), mid(j)).0) {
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

    /// (The sides themselves and how they join: Engine's tests.)
    #[test]
    fn the_ground_lies_where_the_pull_says_and_looks_inward() -> EngineResult<()> {
        for (name, side) in SIDES {
            for i in -20..=20 {
                for j in -20..=20 {
                    let (p, up) = ROOM.at(side, REACH * i as f32 / 20., REACH * j as f32 / 20.);
                    if in_passage(p, 0.3) {
                        continue;
                    }
                    let here = underfoot(p + up * 0.9).expect("inside");
                    assert!(
                        here.up.dot(up) > 0.9999 && (here.high - 0.9).abs() < 0.001,
                        "{name} {i} {j}"
                    );
                }
            }
        }
        for mesh in [ground()?, passage_floor()?] {
            let mesh = mesh.build();
            assert!(engine::inside_out::find(&mesh).is_empty());
        }
        Ok(())
    }
}
