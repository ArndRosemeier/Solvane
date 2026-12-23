//! Pineward, a cluster of homes on the first road into Oakhaven.
//! Local +Z points into town. Placement, sight, restored feet and the
//! streamed trees all use this same frame, derived from the actual road.
use crate::towns::{architecture::Batch, landmarks::Art, DoorSite};
use engine::prelude::*;
use engine::settlement::town::TownPlan;
use solvane_areas::continent::{canopy::Style, Continent};
use solvane_base::flat;

mod bower;
mod canopy;
mod cottage;
mod fringe;
mod limbs;
mod walks;

pub(crate) const TOWN: &str = "oakhaven";
const SIDES: [f32; 2] = [-walks::X, walks::X];
const KEEPER: [f32; 2] = [0.96, 0.37];

// Deck centres in the same road frame as the low cottages. First the
// stair landings, then the two homes looking back across the high walk.
pub(super) const PERCHES: [Vec3; 4] = [
    Vec3::new(-21., 7.6, 10.3),
    Vec3::new(21., 8., 10.3),
    Vec3::new(-21., 10.8, -10.6),
    Vec3::new(21., 11.5, -10.6),
];

// The rear pair turns half a turn to greet visitors from the side spans.
// Use the same placement for bodies, doors, trunks, solids and lights.
fn upper_home(i: usize) -> Place {
    let c = PERCHES[i];
    Place::new(c.x, c.y, c.z).with_yaw_deg(if c.z < 0. { 180. } else { 0. })
}

// Keeper numbers 2 and 3 belong to Aelwen and Sedge respectively.
// The other two perches retain the local Pineward leaf roof.
const UPPER_POSTS: [(usize, Option<Style>); 4] = [
    (0, Some(Style::Crystal)),
    (2, Some(Style::Arbor)),
    (3, None),
    (1, None),
];

fn post(n: usize) -> Option<(Vec3, Vec3)> {
    if n == 1 {
        let c = Vec3::new(walks::X, walks::Y, walks::Z);
        return Some((
            c + Vec3::new(KEEPER[0], 0., KEEPER[1]),
            c - Vec3::Z * cottage::DEPTH,
        ));
    }
    let (i, _) = *UPPER_POSTS.get(n.checked_sub(2)?)?;
    let face = upper_home(i).to_matrix();
    Some((
        face.transform_point3(Vec3::new(1., 0., 0.1)),
        face.transform_point3(-Vec3::Z * 1.65),
    ))
}

/// Town plans express yaw as atan2(z,x), in radians.
pub(crate) fn keeper_post(town: &TownPlan, n: usize) -> Option<[f64; 3]> {
    let g = Grove::frame(town)?;
    let (here, door) = post(n)?;
    let at = g.at(here.x, here.z);
    let face = g.at(door.x, door.z) - at;
    Some([at.x as f64, at.z as f64, face.z.atan2(face.x) as f64])
}

pub(crate) fn keeper_height(
    town: &TownPlan,
    n: usize,
    ground: &dyn Fn(f32, f32) -> f32,
) -> Option<f32> {
    Some(Grove::frame(town)?.road_height(ground) + post(n)?.0.y)
}

/// Mutate only via Grove::plan.
pub(crate) struct Grove {
    origin: Vec3,
    across: Vec3,
    along: Vec3,
    yaw: f32,
    stair_feet: [f32; 2],
    fringe: fringe::Fringe,
}

impl Grove {
    fn frame(town: &TownPlan) -> Option<Self> {
        let ([x, z], yaw) = crate::gate::gate_spot(town).ok()?;
        let [s, c] = flat::toward(yaw);
        Some(Self {
            origin: Vec3::new(x as f32, 0., z as f32),
            across: Vec3::new(c, 0., -s),
            along: Vec3::new(s, 0., c),
            yaw,
            fringe: fringe::Fringe::default(),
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
        grove.fringe = fringe::Fringe::plan(&grove, town);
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

    pub(crate) fn over_deck(&self, x: f32, z: f32) -> bool {
        let p = self.local(x, z);
        p.abs().max_element() < 40. && walks::surface(p.x, p.y, self.stair_feet).is_some()
    }

    /// Keep a walker under the bridge on the road, and one above it on the planks.
    pub(crate) fn floor(&self, [x, y, z]: [f32; 3]) -> Option<f32> {
        let p = self.local(x, z);
        let floor = self.origin.y + walks::surface(p.x, p.y, self.stair_feet)?;
        (y >= floor - 0.45).then_some(floor)
    }

    // Each verify route starts on a finished deck and faces down a span.
    // The controller walks the full segment after the town has streamed in.
    pub(crate) fn upper_walk(&self, route: &str) -> Option<(Vec3, Vec3, f32)> {
        let [west, _, far, _] = PERCHES;
        let (a, b) = match route {
            "ascent" => (
                Vec3::new(-walks::X, walks::Y, walks::ASCENT),
                Vec3::new(west.x, west.y, walks::ASCENT),
            ),
            "bough" => (Vec3::new(west.x, west.y, walks::ASCENT), far),
            "sky" => (
                Vec3::new(far.x, far.y, walks::SKY),
                Vec3::new(PERCHES[3].x, PERCHES[3].y, walks::SKY),
            ),
            _ => return None,
        };
        let world = |p: Vec3| self.at(p.x, p.z) + Vec3::Y * p.y;
        let delta = world(b) - world(a);
        Some((world(a) + Vec3::Y * 0.06, world(b), flat::yaw_of(delta)))
    }

    pub(crate) fn crowns(&self) -> impl Iterator<Item = Place> + '_ {
        (0..PERCHES.len()).map(|i| self.pose(limbs::crown(i)))
    }

    fn pose(&self, mut p: Place) -> Place {
        let q = p.position;
        p.position = self.at(q.x, q.z) + Vec3::Y * q.y;
        p.yaw_degrees += self.yaw;
        p
    }

    // Built on the same thread as the nearby town, before its handover.
    pub(crate) fn prepare(&self, land: &Continent) -> EngineResult<Art> {
        let (mut paths, mut boxes) = walks::walks(self.stair_feet)?;
        engine::texgen::layer(engine::texgen::MedievalLayer::Oak).apply_triplanar(&mut paths)?;
        let mut art = Art::default();
        art.deck(paths, self.pose(Place::default()));
        let mut lamps = vec![];
        let mut doors = vec![];
        let mut add_home = |base: Place, mut home: cottage::Cottage| -> EngineResult<()> {
            let frame = base.to_matrix();
            let placed = self.pose(base);
            doors.push(DoorSite {
                at: placed.to_matrix().transform_point3(home.door.at),
                yaw_deg: placed.yaw_degrees + home.door.yaw_deg,
                ..home.door
            });
            // The six interiors share oak grain and the town's day/night glass.
            engine::texgen::layer(engine::texgen::MedievalLayer::Oak)
                .apply_triplanar(&mut home.lining)?;
            art.home(
                placed,
                home.space,
                *doors.last().unwrap(),
                [home.mesh, home.room, home.lining, home.furniture],
            );
            boxes.extend(home.solids.into_iter().map(|(mut p, h)| {
                p.position = frame.transform_point3(p.position);
                p.yaw_degrees += base.yaw_degrees;
                (p, h)
            }));
            for light in home.lamps {
                let p = frame.transform_point3(light);
                lamps.push(self.at(p.x, p.z) + Vec3::Y * p.y);
            }
            Ok(())
        };
        for (i, x) in SIDES.into_iter().enumerate() {
            add_home(
                Place::new(x, walks::Y, walks::Z),
                cottage::cottage(i as u32)?,
            )?;
        }
        let mut roofs = Batch::default();
        for (i, style) in UPPER_POSTS {
            let at = upper_home(i);
            let seed = i as u32;
            if let Some(style) = style {
                roofs.perch(style, at, seed)?;
            }
            add_home(at, bower::bower(seed, style)?)?;
        }
        roofs.publish(&mut art, self.pose(Place::default()))?;
        let (roots, needles) = limbs::supports(&mut boxes, |p| {
            let at = self.at(p.x, p.z);
            land.height(at.x, at.z) - self.origin.y
        })?;
        art.add(roots, self.pose(Place::default()));
        art.add(needles, self.pose(Place::default()));
        for (p, h) in boxes {
            art.solid(self.pose(p), h);
        }
        art.lamps = lamps;
        art.doors = doors;
        Ok(art)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The far form of the panes (`Art::home`) still has all of its glass, so
    /// the windows glow from across the valley.
    #[test]
    fn a_cottages_windows_keep_their_glass_from_afar() {
        let glass = |mesh: &Mesh| -> f32 {
            let m = mesh.build();
            let glows = |i: u32| m.surface_overrides.at_or(i as usize, m.surface).emission > 0.;
            (m.indices.chunks_exact(3).filter(|t| glows(t[0])))
                .map(|t| [t[0], t[1], t[2]].map(|i| m.positions[i as usize]))
                .map(|[a, b, c]| (b - a).cross(c - a).length() / 2.)
                .sum()
        };
        for room in [
            cottage::cottage(1).unwrap().room,
            bower::bower(0, None).unwrap().room,
        ] {
            let (near, far) = (glass(&room), glass(&room.simplified(0.35)));
            println!("{far:.2} of {near:.2} m² of glass is left");
            assert!(
                near > 0.5 && far > near * 0.9,
                "{far:.2} of {near:.2} m² of glass is left"
            );
        }
    }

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
            fringe: fringe::Fringe::default(),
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
