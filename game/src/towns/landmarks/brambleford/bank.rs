//! The millers' bank. Use the same hill homes as Brambleford's streets,
//! with each door cut into the slope at the end of a little flagged path.

use super::{drum, Art};
use engine::prelude::*;
use engine::settlement::building::{building_mesh_with, BuildingMat, BuildingMesh};
use engine::settlement::draw::{engine_mesh, split_by_mat};
use engine::settlement::rng::Rng;
use engine::settlement::town::{make_building, BuildingKind, TownPlan, TownSite};
use solvane_areas::continent::Continent;
use solvane_base::flat;

/// In the mill frame. One set of door sites for construction, collision
/// and clearance. The last turns away from the cut edge of the pond.
#[derive(Clone, Copy)]
struct Lodge {
    door: Vec2,
    turn: f32,
    half: Vec2,
}

impl Lodge {
    const fn new(x: f32, z: f32, turn: f32, width: f32, depth: f32) -> Self {
        Self {
            door: Vec2::new(x, z),
            turn,
            half: Vec2::new(width * 0.5, depth * 0.5),
        }
    }

    fn outward(self) -> Vec2 {
        Vec2::new(self.turn, 1.).normalize()
    }

    fn clears(self, p: Vec2) -> bool {
        let d = p - self.door;
        let n = self.outward();
        d.dot(n.perp()).abs() < self.half.x + 3.5
            && (-2. * self.half.y - 5.0..6.5).contains(&d.dot(n))
    }
}

const LODGES: [Lodge; 4] = [
    Lodge::new(-14., -11., 0.21, 9.5, 6.6),
    Lodge::new(0., -23., -0.16, 11., 7.8),
    Lodge::new(17., -11., -0.16, 10.6, 6.7),
    Lodge::new(26.4, -25., 0.10, 8.6, 7.0),
];

pub(super) fn clears(p: Vec2) -> bool {
    LODGES.iter().any(|l| l.clears(p))
}

pub(super) fn build(
    plan: &TownPlan,
    land: &Continent,
    base: Place,
    stone: &mut Mesh,
    trim: &mut Mesh,
    art: &mut Art,
) -> EngineResult<()> {
    let frame = base.to_matrix();
    let height = |x: f64, z: f64| {
        let p = frame.transform_point3(Vec3::new(x as f32, 0., z as f32));
        f64::from(land.height(p.x, p.z) - p.y)
    };
    let mut site = TownSite::new(plan.seed, 0., 0., 1., &height);
    site.culture = plan.culture.clone();
    let mut rng = Rng::new(plan.seed ^ 0x5eed_6272);
    let mut homes = BuildingMesh::default();
    for (i, l) in LODGES.into_iter().enumerate() {
        let n = l.outward();
        let u = n.perp();
        let c = l.door - n * l.half.y;
        let id = plan.buildings.len() + i;
        let mut b = make_building(
            id,
            BuildingKind::Cottage,
            c.x.into(),
            c.y.into(),
            u.x.into(),
            u.y.into(),
            (-n.x).into(),
            (-n.y).into(),
            l.half.x.into(),
            l.half.y.into(),
            false,
            false,
            true,
            id as i64,
            &site,
            &mut rng,
        );
        // A dug-in house takes its sill from the path, not the top of
        // the slope behind it. The turf shell remains buried at the back.
        b.floor_y = b.door_ground_y + 0.14;
        b.ground_y = b.ground_y.min(b.door_ground_y);
        homes.append(&building_mesh_with(&b, [0.; 3], true, true));
        if b.form == engine::settlement::town::BuildingForm::Burrow {
            threshold(trim, l, b.floor_y as f32, i, height)?;
        }

        // Like other closed burrows the front stops at the door. Extend
        // the sides and back to the shoulder of the turf shell.
        let centre = c - n * 1.1;
        let mut body = base;
        body.position =
            frame.transform_point3(Vec3::new(centre.x, b.floor_y as f32 + 1.35, centre.y));
        body.yaw_degrees += flat::yaw_of(n);
        art.solid(body, Vec3::new(l.half.x + 0.85, 2.1, l.half.y + 1.1));

        for j in 0..8 {
            let t = j as f32;
            let p = l.door + n * (1.1 + t * 0.61) + u * (0.26 * (t * 0.74 + i as f32).sin());
            let tint = if j % 3 == 0 {
                rgb(185, 178, 132)
            } else {
                rgb(217, 215, 188)
            };
            let y = height(p.x.into(), p.y.into()) as f32 - 0.085;
            drum(stone, Vec3::new(p.x, y, p.y), Vec3::Y, 0.31, 0.26, tint)?;
        }
    }

    // One batch per material across the whole bank. The recipe uses
    // glass both for brass knobs and panes. Keep the knobs unlit.
    for (mat, tint) in homes.mat.iter_mut().zip(&mut homes.tint) {
        if *mat == BuildingMat::Glass {
            if tint[0] > tint[2] {
                *mat = BuildingMat::Tile;
            } else {
                *tint = [255, 190, 103];
            }
        }
    }
    for part in split_by_mat(&homes) {
        let Some(&mat) = part.mat.first() else {
            continue;
        };
        let mut mesh = engine_mesh(&part, mat, 0.28)?;
        if mat == BuildingMat::Glass {
            super::light_panes(&mut mesh);
        }
        art.add(mesh, base);
    }
    Ok(())
}

/// Climbing roses tied to the existing circular timber frame, and small
/// clumps either side of the flags. Keep the centre of the path uncovered.
fn threshold(
    m: &mut Mesh,
    l: Lodge,
    y: f32,
    i: usize,
    height: impl Fn(f64, f64) -> f64,
) -> EngineResult<()> {
    let dir = l.outward();
    let n = Vec3::new(dir.x, 0., dir.y);
    let tangent = Vec3::Y.cross(n);
    let centre = Vec3::new(l.door.x, y + 0.85, l.door.y);
    let dye = [
        rgb(232, 99, 124),
        rgb(255, 230, 164),
        rgb(210, 66, 73),
        rgb(213, 134, 208),
    ][i % 4];
    // The oak ring is centred 2 cm proud of the facade with a 9 cm bead.
    let anchor = |t: f32| {
        let a = (t - 0.5) * 3.76;
        centre + tangent * (0.98 * a.sin()) + Vec3::Y * (0.98 * a.cos()) + n * 0.102
    };
    super::garden::rose(m, n, anchor, i as u64, dye)?;
    for side in [-1., 1.] {
        for j in 0..3 {
            let at = l.door
                + dir * (0.86 + j as f32 * 0.53)
                + dir.perp() * side * (1.15 + 0.12 * (j as f32 * 3.6).cos());
            let foot = Vec3::new(at.x, height(at.x.into(), at.y.into()) as f32 - 0.09, at.y);
            super::garden::clump(m, foot, n, 0.64 - 0.066 * j as f32, (3 * i + j) as u64)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn garden_stays_around_the_door_and_the_first_flagstones() {
        let l = Lodge::new(0., 0., 0., 10., 7.);
        let mut m = Mesh::new();
        threshold(&mut m, l, 0.14, 1, |_, _| 0.).unwrap();
        let (lo, hi) = m.bounds().unwrap();
        assert!(lo.y < 0. && hi.y < 2.4 && lo.z > 0. && hi.z < 2.4);
        assert!(lo.x > -1.7 && hi.x < 1.7);
        assert!(m.face_count() < 1100);
    }

    #[test]
    fn millers_can_reach_the_bank_and_leave_the_wheel_in_view() {
        let frame = super::super::frame(0.).to_matrix();
        for l in LODGES {
            let n = l.outward();
            for offset in [-1., 1.] {
                for depth in [0., -2. * l.half.y - 2.2] {
                    let p = l.door + n * depth + n.perp() * offset * (l.half.x + 0.85);
                    let world = frame.transform_point3(Vec3::new(p.x, 0., p.y));
                    assert!(super::super::clears(world.x, world.z));
                    assert!(p.y < -8.6);
                }
            }
            for step in 0..=6 {
                let p = l.door + n * (step as f32);
                assert!(l.clears(p));
                assert!(p.x.abs() > 10. || p.y < -12.);
                for other in LODGES {
                    if other.door == l.door {
                        continue;
                    }
                    let d = p - other.door;
                    let outward = other.outward();
                    assert!(
                        d.dot(outward.perp()).abs() > other.half.x + 1.5
                            || !(-2. * other.half.y - 3.2..0.).contains(&d.dot(outward))
                    );
                }
            }
        }
    }
}
