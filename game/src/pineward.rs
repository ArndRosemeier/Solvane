//! Pineward, a cluster of homes on the first road into Oakhaven.
//! Local +Z points into town. Placement, sight, restored feet and the
//! streamed trees all use this same frame, derived from the actual road.
use engine::prelude::*;
use engine::settlement::draw::SpawnedTown;
use engine::settlement::solids::SolidBox;
use engine::settlement::town::TownPlan;
use solvane_areas::continent::Continent;

mod cottage;
mod walks;

pub(crate) const TOWN: &str = "oakhaven";
const SIDES: [f32; 2] = [-walks::X, walks::X];
const KEEPER: [f32; 2] = [0.96, 0.37];

/// A keeper stands just off the straight approach, facing the door.
/// Town plans express yaw as atan2(z,x), in radians.
pub(crate) fn keeper_post(town: &TownPlan) -> Option<[f64; 3]> {
    let g = Grove::frame(town)?;
    let at = g.at(walks::X + KEEPER[0], walks::Z + KEEPER[1]);
    let face = g.at(walks::X, walks::Z - cottage::DEPTH) - at;
    Some([at.x as f64, at.z as f64, face.z.atan2(face.x) as f64])
}

pub(crate) fn keeper_height(town: &TownPlan, ground: &dyn Fn(f32, f32) -> f32) -> Option<f32> {
    Some(Grove::frame(town)?.road_height(ground) + walks::Y)
}

/// Mutate only via Grove::plan.
pub(crate) struct Grove {
    origin: Vec3,
    across: Vec3,
    along: Vec3,
    yaw: f32,
    stair_feet: [f32; 2],
}

impl Grove {
    fn frame(town: &TownPlan) -> Option<Self> {
        let ([x, z], yaw) = crate::gate::gate_spot(town).ok()?;
        let (s, c) = yaw.to_radians().sin_cos();
        Some(Self {
            origin: Vec3::new(x as f32, 0., z as f32),
            across: Vec3::new(c, 0., -s),
            along: Vec3::new(s, 0., c),
            yaw,
            stair_feet: [0.; 2],
        })
    }

    // Sample the uphill end of the crossing, both for the buildings and
    // for the keeper, whose placement doesn't wait for a rendered town.
    fn road_height(&self, ground: &dyn Fn(f32, f32) -> f32) -> f32 {
        let crossing = self.at(0., walks::Z + 3.);
        ground(crossing.x, crossing.z)
    }

    pub(crate) fn plan(town: &TownPlan, land: &Continent) -> Option<Self> {
        let mut grove = Self::frame(town)?;
        grove.origin.y = grove.road_height(&|x, z| land.height(x, z));
        grove.stair_feet = SIDES.map(|x| {
            let at = grove.at(x, walks::FOOT);
            land.height(at.x, at.z) - grove.origin.y
        });
        Some(grove)
    }

    pub(crate) fn at(&self, x: f32, z: f32) -> Vec3 {
        self.origin + self.across * x + self.along * z
    }

    pub(crate) fn local(&self, x: f32, z: f32) -> Vec2 {
        let offset = Vec3::new(x, 0., z) - self.origin;
        Vec2::new(offset.dot(self.across), offset.dot(self.along))
    }

    pub(crate) fn approach(&self) -> (Vec3, f32) {
        (self.at(0., -5.), self.yaw)
    }

    pub(crate) fn inside(&self) -> Vec3 {
        self.at(walks::X, walks::Z - 0.2) + Vec3::Y * walks::Y
    }

    pub(crate) fn walk(&self, stairs: bool) -> (Vec3, Vec3) {
        if stairs {
            (
                self.at(walks::X, walks::FOOT - 1.6),
                self.at(walks::X, 7.45) + Vec3::Y * walks::Y,
            )
        } else {
            (self.approach().0, self.at(0., 17.))
        }
    }

    /// Keep a walker under the bridge on the road, and one above it on the planks.
    pub(crate) fn floor(&self, [x, y, z]: [f32; 3]) -> Option<f32> {
        let p = self.local(x, z);
        let floor = self.origin.y + walks::surface(p.x, p.y, self.stair_feet)?;
        (y >= floor - 0.45).then_some(floor)
    }

    fn pose(&self, mut p: Place) -> Place {
        let q = p.position;
        p.position = self.at(q.x, q.z) + Vec3::Y * q.y;
        p.yaw_degrees += self.yaw;
        p
    }

    // Built on the same thread as the nearby town, before its handover.
    pub(crate) fn prepare(&self) -> EngineResult<Homes> {
        let (paths, mut boxes) = walks::walks(self.stair_feet)?;
        let mut meshes = vec![(paths.prepare(), self.pose(Place::default()))];
        let mut lamps = vec![];
        for (i, x) in SIDES.into_iter().enumerate() {
            let base = Place::new(x, walks::Y, walks::Z);
            let mut home = cottage::cottage(i as u32)?;
            // Reuse the town's oak grain on the lining. Only the outer shell
            // gets rain stains and lichen, never the books and bedding.
            engine::texgen::layer(engine::texgen::MedievalLayer::Oak)
                .apply_triplanar(&mut home.lining)?;
            for part in [home.room, home.lining, home.mesh] {
                meshes.push((part.prepare(), self.pose(base)));
            }
            boxes.extend(home.solids.into_iter().map(|(mut p, h)| {
                p.position += base.position;
                (p, h)
            }));
            for mut p in home.lamps {
                p += base.position;
                lamps.push(self.at(p.x, p.z) + Vec3::Y * p.y);
            }
        }
        let solids = boxes.into_iter().map(|(p, h)| (self.pose(p), h)).collect();
        Ok(Homes {
            meshes,
            solids,
            lamps,
        })
    }
}

/// Mutate only via Homes::spawn_some. All handles leave with the town.
pub(crate) struct Homes {
    meshes: Vec<(PreparedMesh, Place)>,
    solids: Vec<(Place, Vec3)>,
    pub(crate) lamps: Vec<Vec3>,
}

impl Homes {
    pub(crate) fn cover(&self) -> impl Iterator<Item = SolidBox> + '_ {
        self.solids.iter().map(|(p, h)| SolidBox {
            center: p.position.to_array().map(f64::from),
            half: h.to_array().map(f64::from),
            yaw_deg: p.yaw_degrees.into(),
            pitch_deg: -f64::from(p.pitch_degrees),
        })
    }

    pub(crate) fn spawn_some(
        &mut self,
        world: &mut World,
        into: &mut SpawnedTown,
        limit: usize,
    ) -> EngineResult<bool> {
        if !self.solids.is_empty() {
            for _ in 0..limit.max(1) {
                let Some((p, h)) = self.solids.pop() else {
                    break;
                };
                into.solids.push(world.add_collider_box(p, h)?);
            }
            return Ok(false);
        }
        if let Some((mesh, p)) = self.meshes.pop() {
            into.panes.push(world.place_prepared(mesh, p)?);
        }
        Ok(self.meshes.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pineward_keeper_and_approach_fit_inside_the_actual_walls() {
        let room = cottage::cottage(1).unwrap();
        let clear = |at: Vec3, margin: f32| {
            room.solids.iter().all(|(p, half)| {
                let local = p.to_matrix().inverse().transform_point3(at);
                (local.abs() - *half).max_element() > margin
            })
        };
        for i in 0..=30 {
            let z = -2.6 + i as f32 * 0.08;
            for h in [0.4, 1.0, 1.75] {
                assert!(clear(Vec3::new(0., h, z), 0.4), "blocked at z={z}");
            }
        }
        for h in [0.4, 1., 1.75] {
            assert!(clear(Vec3::new(KEEPER[0], h, KEEPER[1]), 0.4));
        }
        // Both piers and the back wall stop a player and block sight.
        for x in [-1.4, 1.4] {
            assert!(!clear(Vec3::new(x, 1., -cottage::DEPTH + 0.06), 0.));
        }
        assert!(!clear(Vec3::new(0., 1., cottage::DEPTH - 0.06), 0.));
        assert!((22..42).any(|i| !clear(Vec3::new(0., i as f32 * 0.1, 0.), 0.01)));
        assert!(room.lamps[0].z < -cottage::DEPTH && room.lamps[1].z.abs() < cottage::DEPTH);
    }

    #[test]
    fn pineward_road_and_bridge_restore_at_different_heights() {
        let g = Grove {
            origin: Vec3::new(42., 23., -50.),
            across: -Vec3::Z,
            along: Vec3::X,
            yaw: 90.,
            stair_feet: [-2.1, -3.1],
        };
        let road = g.at(0., 12.05);
        assert!(g.floor(road.to_array()).is_none());
        let bridge = g.floor((road + Vec3::Y * 3.6).to_array()).unwrap();
        assert!((bridge - road.y) > 2.7);
        let porch = g.pose(Place::new(6.5, 3.6, 7.25));
        assert_eq!(g.floor(porch.position.to_array()), Some(porch.position.y));
        assert_eq!(porch.yaw_degrees, 90.);
        assert_eq!(g.floor(g.inside().to_array()), Some(g.inside().y));
        assert_eq!(g.floor(g.at(walks::X, walks::Z).to_array()), None);
    }
}
