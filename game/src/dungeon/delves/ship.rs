//! A burial ship set into the chalk. Build the planking, prow and votives on
//! the loader. Host cover, the physical rails and this hull all use the same
//! surveyed gunwales. Both ends are open down the middle for the through path.

use super::{collider, DelvePlan, FixtureKind, InfillBox};
use crate::dungeon::add_turned_box;
use crate::land::quad;
use crate::towns::landmarks::beam;
use engine::prelude::*;
use std::f32::consts::TAU;

pub(super) fn prepare(
    plan: &DelvePlan,
    scenery: &mut Vec<(PreparedMesh, Place)>,
    solids: &mut Vec<(Place, Vec3)>,
    lamps: &mut Vec<Lamp>,
) -> EngineResult<()> {
    let Some(deck) = plan.ship_deck() else {
        return Ok(());
    };
    let place = anchor(deck);
    let rails = plan.ship_rails();
    let mut art = Ship::carve(place, &rails, &plan.fixtures)?;
    solids.extend(rails.iter().map(collider));
    support(place, &rails, solids);

    art.oak.set_surface_material(SurfaceMaterial {
        roughness: 1.,
        ..SurfaceMaterial::DEFAULT
    });
    texture_layer(MedievalLayer::Oak).apply_triplanar(&mut art.oak)?;
    art.bronze.set_surface_material(SurfaceMaterial {
        roughness: 0.53,
        metallic: 0.57,
        ..SurfaceMaterial::METAL
    });
    art.glass.set_surface_material(SurfaceMaterial {
        emission: 1.8,
        ..SurfaceMaterial::GLOWING
    });
    art.bronze.append_translated(&art.glass, Vec3::ZERO)?;
    scenery.push((art.oak.prepare(), place));
    scenery.push((art.bronze.prepare(), place));
    for p in art.votives {
        lamps.push(
            Lamp::point(
                place.to_matrix().transform_point3(p),
                rgb(255, 164, 73),
                1.65,
                4.2,
            )
            .flicker(0.13)
            .shadows(false),
        );
    }
    Ok(())
}

const BOARD_TOP: f32 = 0.055;

fn anchor(deck: &solvane_areas::dungeon::DelveRoom) -> Place {
    let [x, y, z] = deck.center;
    Place::new(x, y, z).with_yaw_deg(deck.yaw_deg)
}

/// The host's structural boxes already contain the upright gunwales. Like
/// stair treads, the level walking surface goes into physical collision once,
/// never into the host's walls. The same profile serves live and headless runs.
pub(super) fn deck_support(plan: &DelvePlan, out: &mut Vec<(Place, Vec3)>) {
    if let Some(deck) = plan.ship_deck() {
        support(anchor(deck), &plan.ship_rails(), out);
    }
}

fn support(place: Place, rails: &[InfillBox], out: &mut Vec<(Place, Vec3)>) {
    let local = place.to_matrix().inverse();
    let (port, starboard) = rails.split_at(rails.len() / 2);
    for (l, r) in port.iter().zip(starboard) {
        let l = Rail::new(local, l);
        let r = Rail::new(local, r);
        // Split each taper until the stepped edges are inside the oak ribs.
        let count = ((l.foot(1.).x - l.foot(0.).x).abs() / l.half.x)
            .ceil()
            .max(1.) as usize;
        let half_z = (l.foot(1.).z - l.foot(0.).z) / (2. * count as f32);
        for i in 0..count {
            let t = (i as f32 + 0.5) / count as f32;
            let (a, b) = (l.foot(t), r.foot(t));
            let center = (a + b) * 0.5 + Vec3::Y * (BOARD_TOP - 0.17);
            let mut slab = place;
            slab.position = place.to_matrix().transform_point3(center);
            out.push((slab, Vec3::new((b.x - a.x) * 0.5, 0.17, half_z + 0.001)));
        }
    }
}

#[derive(Default)]
struct Ship {
    oak: Mesh,
    bronze: Mesh,
    glass: Mesh,
    votives: [Vec3; 3],
}

// An oriented frame for one solid length of strakes, in ship coordinates.
// Point the longitudinal axis aft even if a survey box was drawn in reverse.
struct Rail {
    center: Vec3,
    along: Vec3,
    right: Vec3,
    half: Vec3,
}

impl Rail {
    fn new(to_ship: Mat4, b: &InfillBox) -> Self {
        let (place, half) = collider(b);
        let frame = to_ship * place.to_matrix();
        let along = frame.transform_vector3(Vec3::Z);
        let along = if along.z < 0. { -along } else { along };
        Self {
            center: frame.transform_point3(Vec3::ZERO),
            right: Vec3::Y.cross(along),
            along,
            half,
        }
    }

    fn foot(&self, t: f32) -> Vec3 {
        self.center + self.along * ((2. * t - 1.) * self.half.z) - Vec3::Y * self.half.y
    }

    fn axes(&self) -> [Vec3; 3] {
        [self.right, Vec3::Y, self.along]
    }
}

fn brass() -> Color {
    rgb(228, 199, 144)
}

fn tar() -> Color {
    rgb(58, 52, 45)
}

impl Ship {
    fn carve(
        place: Place,
        boxes: &[InfillBox],
        fixtures: &[solvane_areas::dungeon::DelveFixture],
    ) -> EngineResult<Self> {
        let mut ship = Self::default();
        let local = place.to_matrix().inverse();
        let rails: Vec<_> = boxes.iter().map(|b| Rail::new(local, b)).collect();
        let (port, starboard) = rails.split_at(rails.len() / 2);
        for (l, r) in port.iter().zip(starboard) {
            ship.deck(l, r)?;
            ship.side(l)?;
            ship.side(r)?;
        }
        ship.prow(starboard[0].foot(0.))?;
        let shelf = &starboard[1];
        for i in 0..3 {
            let at = shelf.foot(0.06 + i as f32 * 0.31) + Vec3::Y * (shelf.half.y * 2.);
            ship.lantern(at, i)?;
        }

        // A riveted socket meets the moving handle at its actual pivot.
        for fixture in fixtures {
            if let FixtureKind::BarredReturn { lever, .. } = &fixture.kind {
                let p = local.transform_point3(Vec3::from_array(*lever));
                let pivot = p + Vec3::Y * 1.15;
                ship.oak
                    .add_box(p + Vec3::Y * 0.55, [0.23, 1.12, 0.23], rgb(152, 135, 105))?;
                ship.bronze.add_box(pivot, [0.30, 0.15, 0.30], tar())?;
                let axle =
                    Quat::from_rotation_y((fixture.yaw_deg - place.yaw_degrees).to_radians())
                        * Vec3::X;
                cylinder(&mut ship.bronze, pivot, axle, 0.103, 0.356, brass())?;
            }
        }
        Ok(ship)
    }

    fn deck(&mut self, port: &Rail, starboard: &Rail) -> EngineResult<()> {
        // Each tapered span is filled from its own two rails. Shallow boards
        // overlap a dark caulking bed so the seams never reveal terrain.
        let n = ((port.foot(1.).z - port.foot(0.).z) / 0.305).round() as usize;
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let (a, b) = (port.foot(t), starboard.foot(t));
            let length = b.x - a.x;
            let w = (port.foot(1.).z - port.foot(0.).z) / n as f32;
            let mid = (a + b) * 0.5;
            let tone = ((i * 17 + 3) % 13) as f32 / 13.;
            let color = rgb(139, 151, 160).lerp(rgb(210, 224, 223), tone);
            self.oak.add_box(
                mid + Vec3::Y * (BOARD_TOP - 0.18),
                [length, 0.36, w - 0.009],
                color,
            )?;
            if i % 2 == 0 {
                for s in [-1., 1.] {
                    let bolt = mid + Vec3::new(s * (0.5 * length - 0.36), BOARD_TOP, 0.);
                    self.bronze.add_box(bolt, [0.042, 0.014, 0.042], tar())?;
                }
            }
        }
        let a = port.foot(0.);
        let b = starboard.foot(0.);
        let c = starboard.foot(1.);
        let d = port.foot(1.);
        quad(
            &mut self.oak,
            &Mat4::from_translation(Vec3::Y * 0.031),
            [a, b, c, d],
            Vec3::Y,
            tar(),
        )
    }

    fn side(&mut self, r: &Rail) -> EngineResult<()> {
        let outward = r.right * r.center.x.signum();
        let h = r.half.y * 2.;
        // The topmost strake ends inside the rail that lies on it.
        let stride = (h - 0.05) / 5.;
        // The lower edge of each strake laps the one below it. Raised
        // clinker edges and tar seams keep their relief under raking light.
        for i in 0..5 {
            let mid = r.foot(0.5) + Vec3::Y * ((i as f32 + 0.5) * stride);
            let tint = [141, 171, 151, 194, 139][i];
            let w = r.half.x * (0.58 + 0.042 * i as f32);
            add_turned_box(
                &mut self.oak,
                mid,
                r.axes(),
                Vec3::new(w, stride * 0.51, r.half.z + 0.02),
                rgb(tint, tint - 8, tint - 15),
            )?;
            add_turned_box(
                &mut self.oak,
                mid - Vec3::Y * (stride * 0.36),
                r.axes(),
                Vec3::new(w + 0.017, 0.021, r.half.z + 0.02),
                rgb(99, 85, 76),
            )?;
        }
        add_turned_box(
            &mut self.oak,
            r.foot(0.5) + Vec3::Y * (h - 0.055),
            r.axes(),
            Vec3::new(r.half.x + 0.024, 0.055, r.half.z + 0.025),
            rgb(212, 185, 157),
        )?;
        let ribs = (r.half.z * 1.55).ceil() as usize;
        for j in 0..=ribs {
            let t = (j as f32 / ribs as f32) * 0.96 + 0.02;
            let base = r.foot(t);
            add_turned_box(
                &mut self.oak,
                base + Vec3::Y * r.half.y,
                r.axes(),
                Vec3::new(r.half.x, r.half.y - 0.01, 0.078),
                rgb(113, 101, 90),
            )?;
            for band in [0.21, 0.85] {
                let p = base + Vec3::Y * h * band;
                add_turned_box(
                    &mut self.bronze,
                    p,
                    r.axes(),
                    Vec3::new(r.half.x + 0.012, 0.051, 0.092),
                    tar(),
                )?;
                for face in [-1., 1.] {
                    let rivet = p + outward * face * (r.half.x + 0.018);
                    add_turned_box(
                        &mut self.bronze,
                        rivet,
                        r.axes(),
                        Vec3::new(0.014, 0.023, 0.023),
                        brass(),
                    )?;
                }
            }
        }
        Ok(())
    }

    fn prow(&mut self, foot: Vec3) -> EngineResult<()> {
        // Cross sections of the carved sea bird from the keel up the swept
        // neck and out to the hooked bill. Turn the head across the ship so
        // even an approach down the axis sees the profile between the bars.
        let forward = Vec3::new(-0.88, 0., -0.475).normalize();
        let cheek = Vec3::Y.cross(forward);
        let point = |s: f32, y: f32, x: f32| foot + forward * s + Vec3::Y * y + cheek * x;
        let cuts = [
            (-0.37, 0.02, 0.17, 0.02),
            (-0.43, 0.90, 0.26, 0.90),
            (-0.54, 1.24, 0.12, 1.24),
            (-0.63, 1.65, -0.05, 1.65),
            (-0.66, 2.03, -0.15, 2.03),
            (-0.61, 2.37, -0.17, 2.32),
            (-0.48, 2.73, -0.12, 2.57),
            (-0.27, 3.02, 0.01, 2.76),
            (0.00, 3.22, 0.16, 2.79),
            (0.28, 3.28, 0.29, 2.77),
            (0.53, 3.22, 0.45, 2.80),
            (0.73, 3.10, 0.62, 2.88),
            (0.87, 2.93, 0.73, 2.84),
            (0.91, 2.72, 0.85, 2.72),
        ];
        let section = |(a, y, b, h): (f32, f32, f32, f32)| {
            [
                point(a, y, 0.154),
                point(b, h, 0.154),
                point(b, h, -0.154),
                point(a, y, -0.154),
            ]
        };
        for (i, pair) in cuts.windows(2).enumerate() {
            let a = section(pair[0]);
            let b = section(pair[1]);
            for k in 0..4 {
                let j = (k + 1) % 4;
                let across = (a[j] - a[k]).normalize();
                let tangent = (b[k] - a[k]).normalize();
                let n = tangent.cross(across).normalize_or_zero();
                let surface = [a[k], a[j], b[j], b[k]];
                if i < 10 {
                    quad(
                        &mut self.oak,
                        &Mat4::IDENTITY,
                        surface,
                        n,
                        rgb(197, 167, 130),
                    )?;
                } else {
                    quad(&mut self.bronze, &Mat4::IDENTITY, surface, n, brass())?;
                }
                if (1..10).contains(&i) {
                    beam(&mut self.bronze, a[k], b[k], 0.027, brass())?;
                }
            }
        }
        quad(
            &mut self.bronze,
            &Mat4::IDENTITY,
            section(cuts[cuts.len() - 1]),
            -Vec3::Y,
            tar(),
        )?;

        // Struck bronze eyes and inlaid returning wave on each cheek.
        let eye = point(0.30, 3.045, 0.);
        cylinder(&mut self.bronze, eye, cheek, 0.103, 0.336, brass())?;
        cylinder(&mut self.bronze, eye, cheek, 0.059, 0.35, tar())?;
        for s in [-1., 1.] {
            let at = |u, y| point(u, y, 0.164 * s);
            let mut last = at(-0.53, 2.38);
            for (u, y) in [
                (-0.53, 2.11),
                (-0.46, 1.96),
                (-0.32, 1.77),
                (-0.23, 1.56),
                (-0.24, 1.44),
                (-0.32, 1.38),
                (-0.41, 1.43),
                (-0.38, 1.54),
            ] {
                let next = at(u, y);
                beam(&mut self.bronze, last, next, 0.054, rgb(246, 232, 198))?;
                last = next;
            }
        }
        Ok(())
    }

    fn lantern(&mut self, base: Vec3, index: usize) -> EngineResult<()> {
        let glass = base + Vec3::Y * 0.235;
        self.votives[index] = glass;
        cylinder(
            &mut self.glass,
            glass,
            Vec3::Y,
            0.145,
            0.345,
            rgb(255, 176, 76),
        )?;
        for (y, r, h) in [
            (0.04, 0.191, 0.08),
            (0.43, 0.194, 0.07),
            (0.49, 0.124, 0.06),
        ] {
            cylinder(&mut self.bronze, base + Vec3::Y * y, Vec3::Y, r, h, tar())?;
        }
        // Opposed diagonals leave diamonds of glowing amber between them.
        let rim = |i: i32, h: f32| {
            let a = i as f32 * TAU / 8.;
            base + Vec3::new(0.18 * a.sin(), h, 0.18 * a.cos())
        };
        for i in 0..8 {
            for j in [i - 1, i + 1] {
                beam(&mut self.bronze, rim(i, 0.069), rim(j, 0.403), 0.019, tar())?;
            }
        }
        let bail = |i: i32| {
            let a = i as f32 * TAU / 20.;
            base + Vec3::new(0.097 * a.cos(), 0.507 + 0.138 * a.sin(), 0.)
        };
        for i in 0..10 {
            beam(&mut self.bronze, bail(i), bail(i + 1), 0.022, brass())?;
        }
        Ok(())
    }
}

fn cylinder(
    out: &mut Mesh,
    center: Vec3,
    axis: Vec3,
    radius: f32,
    length: f32,
    tint: Color,
) -> EngineResult<()> {
    out.append_translated(
        &Mesh::cylinder(center, axis, radius, length, 12, tint)?,
        Vec3::ZERO,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_areas::dungeon::Warren;
    

    #[test]
    fn surveyed_gunwales_carry_the_deck_and_three_votives() {
        let dir = solvane_base::repo::data().join("world/veridia/delves.json");
        let delves = Warren::delves_flat(&dir, 55.).unwrap();
        let plan = delves
            .iter()
            .filter_map(|w| w.delve())
            .find(|d| d.ship_deck().is_some())
            .unwrap();
        let place = anchor(plan.ship_deck().unwrap());
        let rails = plan.ship_rails();
        assert_eq!(rails.len(), 6);
        let ship = Ship::carve(place, &rails, &plan.fixtures).unwrap();
        let (min, max) = ship.oak.bounds().unwrap();
        assert!(min.z < -8.4 && max.z > 8.4 && max.y > 3.);
        let mut slabs = vec![];
        deck_support(plan, &mut slabs);
        let mut clear = vec![];
        super::super::reserve_deck(plan, &mut clear);
        let pose = place.to_matrix();
        for n in -16..=16 {
            for x in [-2., 0., 2.] {
                let p = pose.transform_point3(Vec3::new(x, BOARD_TOP, n as f32 * 0.5));
                assert!(slabs.iter().any(|(s, h)| {
                    let d = s.to_matrix().inverse().transform_point3(p).abs();
                    d.x < h.x && (d.y - h.y).abs() < 0.001 && d.z < h.z + 0.001
                }));
                assert!(!rails.iter().any(|b| b.contains(p.to_array(), 0.15)));
                assert!(clear.iter().any(|(c, r)| c.distance(p) < *r));
            }
        }
        for p in ship.votives {
            let foot = pose.transform_point3(p - Vec3::Y * 0.235);
            assert!(rails.iter().any(|b| b.contains(foot.to_array(), 0.001)));
        }
        assert!(ship.votives.windows(2).all(|p| p[0].distance(p[1]) > 1.));
    }
}
