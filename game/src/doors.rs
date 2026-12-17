//! Manually opened doors use the same moving kinematic body as the visible leaf.
//! Sites come from the streamed building plans and the carved dungeon mouths.
use crate::{
    host::Host,
    intent::Intent,
    towns::{DoorSite, NearTowns},
};
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
use std::collections::BTreeMap;

mod art;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Town,
    Mine,
    Barrow,
}

struct Set {
    leaves: [PreparedMesh; 2],
    surround: Option<PreparedMesh>,
}
impl Set {
    fn new(k: Kind) -> EngineResult<Self> {
        Ok(Self {
            leaves: [art::leaf(k, true)?, art::leaf(k, false)?],
            surround: (k != Kind::Town).then(|| art::surround(k)).transpose()?,
        })
    }
}

// Mutate only via Swing::step. An arrival from the other side must not
// flip a moving leaf through someone standing in the opening.
#[derive(Default)]
struct Swing {
    fraction: f32,
    toward: f32,
    hold: f32,
}
impl Swing {
    fn step(&mut self, side: Option<f32>, occupied: bool, dt: f32) -> bool {
        let old = self.fraction;
        if let Some(side) = side {
            if old == 0. {
                self.toward = if side > 0. { -1. } else { 1. };
            }
            self.hold = 1.35;
        } else if occupied && old > 0. {
            self.hold = 1.35;
        } else {
            self.hold = (self.hold - dt).max(0.);
        }
        self.fraction = if self.hold > 0. {
            (old + dt / 0.38).min(1.)
        } else {
            (old - dt / 0.78).max(0.)
        };
        self.fraction != old
    }

    fn pose(&self, site: &DoorSite, index: usize, n: usize) -> Place {
        let w = site.width / n as f32;
        let inside = if index == 0 { 1. } else { -1. };
        let axis = Quat::from_rotation_y(site.yaw_deg.to_radians());
        let center = site.at
            + axis * Vec3::X * (inside * (w - site.width) * 0.5)
            + Vec3::Y * (site.height * 0.5);
        hinged(
            center,
            site.yaw_deg,
            inside * w * 0.5,
            -inside * self.toward * 90. * ease(self.fraction),
        )
        .with_stretch(Vec3::new(
            w - 0.012,
            site.height - 0.035,
            if n == 2 && w > 2. { 3. } else { 1. },
        ))
    }
}

pub(crate) fn ease(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}
/// A signed arm distinguishes the two leaves. Pivot about the same jamb at every angle.
pub(crate) fn hinged(center: Vec3, yaw_deg: f32, arm: f32, delta: f32) -> Place {
    let offset = |angle: f32| Quat::from_rotation_y(angle.to_radians()) * Vec3::X * arm;
    let rotated = center - offset(yaw_deg) + offset(yaw_deg + delta);
    Place::new(rotated.x, rotated.y, rotated.z).with_yaw_deg(yaw_deg + delta)
}
struct Door {
    site: DoorSite,
    leaves: Vec<EntityId>,
    swing: Swing,
    opening: Option<OpeningId>,
    seen: bool,
    into: Vec3,
}

impl Door {
    fn spawn(world: &mut World, site: DoorSite, set: &Set) -> EngineResult<Self> {
        let swing = Swing::default();
        let n = if site.width > 1.6 { 2 } else { 1 };
        let mut leaves = Vec::with_capacity(n);
        for i in 0..n {
            let entity = world.place_prepared(set.leaves[i].clone(), swing.pose(&site, i, n))?;
            world.add_body(
                entity,
                Body::kinematic().shape(BodyShape::Box(Vec3::new(0.5, 0.5, 0.018))),
            )?;
            leaves.push(entity);
        }
        Ok(Self {
            into: Quat::from_rotation_y(site.yaw_deg.to_radians()) * Vec3::Z,
            site,
            leaves,
            swing,
            opening: None,
            seen: true,
        })
    }

    fn step(
        &mut self,
        world: &mut World,
        walkers: &[Vec3],
        host: &Host,
        dt: f32,
    ) -> EngineResult<bool> {
        let before = self.swing.fraction;
        let requested = host
            .door_opener(self.site.at.to_array())
            .map(|from| (Vec3::from_array(from) - self.site.at).dot(self.into));
        let occupied = before > 0.
            && walkers.iter().any(|feet| {
                let d = *feet - self.site.at;
                let along = d.dot(self.into);
                let across = d.x * self.into.z - d.z * self.into.x;
                d.y.abs() < 1.85
                    && along.abs() < 1.15 + self.site.width * 0.55
                    && across.abs() < self.site.width * 0.5 + 0.65
            });
        if self.swing.step(requested, occupied, dt) {
            if let Some(id) = self.opening {
                world.set_opening_open(id, self.swing.fraction > 0.)?;
            }
            for (i, &e) in self.leaves.iter().enumerate() {
                world.set_place(e, self.swing.pose(&self.site, i, self.leaves.len()))?;
            }
        }
        Ok(before < 1. && self.swing.fraction == 1.)
    }
}

/// Mutate only via Doors::install and Doors::update.
pub struct Doors {
    town: Set,
    mine: Set,
    barrow: Set,
    permanent: Vec<Door>,
    streamed: BTreeMap<[u32; 3], Door>,
    walkers: Vec<Vec3>,
    opened: u32,
    closed: u32,
}

impl Doors {
    pub fn new() -> EngineResult<Self> {
        Ok(Self {
            town: Set::new(Kind::Town)?,
            mine: Set::new(Kind::Mine)?,
            barrow: Set::new(Kind::Barrow)?,
            permanent: vec![],
            streamed: BTreeMap::new(),
            walkers: vec![],
            opened: 0,
            closed: 0,
        })
    }

    /// Both click and key select a real, reachable, closed leaf. The host
    /// checks reach again before broadcasting the opening to the party.
    pub fn request(
        &self,
        world: &World,
        me: EntityId,
        feet: Vec3,
        clicked: Option<EntityId>,
    ) -> Option<Intent> {
        self.permanent
            .iter()
            .chain(self.streamed.values())
            .filter_map(|door| {
                let delta = door.site.at - feet;
                let range = delta.length_squared();
                if range > 25.
                    || delta.y.abs() >= 1.85
                    || door.swing.fraction > 0.
                    || clicked.is_some_and(|id| !door.leaves.contains(&id))
                {
                    return None;
                }
                let eye = feet + Vec3::Y * 1.35;
                // Aim off the narrow centre seam between the two panels.
                let side = Vec3::new(door.into.z, 0., -door.into.x);
                let handle = door.site.at + Vec3::Y * 1.25 + side * (door.site.width * 0.2);
                let ray = handle - eye;
                let hit =
                    world.cast_ray_ignoring(eye, ray.try_normalize()?, ray.length() + 0.12, me)?;
                door.leaves
                    .contains(&hit.entity?)
                    .then_some((range, door.site.at))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, at)| Intent::OpenDoor(at.to_array()))
    }

    /// During initial dungeon dressing. Natural caves stay open.
    pub fn install(&mut self, world: &mut World, w: &Warren) -> EngineResult<()> {
        let Some(h) = w.hollow() else { return Ok(()) };
        let set = match h.theme.as_str() {
            "mine" => &self.mine,
            "barrow" => &self.barrow,
            _ => return Ok(()),
        };
        let rot = Quat::from_rotation_y(h.yaw_deg.to_radians());
        let at = Vec3::from_array(w.file().site.yard.at) + rot * Vec3::Z * 6.6;
        let site = DoorSite {
            at,
            yaw_deg: h.yaw_deg,
            width: 4.8,
            height: 4.3,
        };
        let frame = Place::new(at.x, at.y, at.z).with_yaw_deg(h.yaw_deg);
        world.place_prepared(set.surround.as_ref().unwrap().clone(), frame)?;
        for (u, y, half) in [
            (-3.55, 2.1, Vec3::new(1.15, 2.35, 0.27)),
            (3.55, 2.1, Vec3::new(1.15, 2.35, 0.27)),
            (0., 5.4, Vec3::new(4.7, 1.1, 0.27)),
        ] {
            let p = at + rot * Vec3::new(u, y, 0.);
            world.add_collider_box(Place::new(p.x, p.y, p.z).with_yaw_deg(h.yaw_deg), half)?;
        }
        self.permanent.push(Door::spawn(world, site, set)?);
        Ok(())
    }

    pub fn update(
        &mut self,
        world: &mut World,
        towns: &NearTowns,
        host: &Host,
        dt: f32,
    ) -> EngineResult<()> {
        self.walkers.clear();
        for (_, a) in host.players() {
            self.walkers.push(Vec3::from_array(a.feet));
            if let Some(pet) = host.fight().pet_of(a.unit) {
                self.walkers
                    .push(Vec3::from_array(host.fight().unit(pet).pos()));
            }
        }
        let mut budget = 4u32;
        for (site, opening) in towns.linked_doors() {
            // Keep the leaves until the distant closed facade takes over.
            let distance = engine::settlement::draw::TOWN_NEAR + 45.;
            if world.camera().eye().distance_squared(site.at) > distance * distance
                && !self
                    .walkers
                    .iter()
                    .any(|p| p.distance_squared(site.at) < distance * distance)
            {
                if let Some(id) = opening {
                    world.set_opening_open(id, false)?;
                }
                continue;
            }
            let key = site.at.to_array().map(f32::to_bits);
            if let Some(d) = self.streamed.get_mut(&key) {
                d.opening = opening;
                d.seen = true
            } else if budget > 0
                || self
                    .walkers
                    .iter()
                    .any(|p| p.distance_squared(site.at) < 100.)
            {
                let mut door = Door::spawn(world, *site, &self.town)?;
                door.opening = opening;
                if let Some(id) = opening {
                    world.set_opening_open(id, false)?;
                }
                self.streamed.insert(key, door);
                budget = budget.saturating_sub(1);
            }
        }
        self.streamed.retain(|_, d| {
            if !d.seen {
                for &e in &d.leaves {
                    world.despawn(e);
                }
            }
            std::mem::take(&mut d.seen)
        });
        for door in self.permanent.iter_mut().chain(self.streamed.values_mut()) {
            let moving = door.swing.fraction > 0.;
            self.opened += u32::from(door.step(world, &self.walkers, host, dt)?);
            self.closed += u32::from(moving && door.swing.fraction == 0.);
        }
        world.report("hinged_doors_opened", self.opened);
        world.report("hinged_doors_closed", self.closed);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn click_resolves_only_the_reachable_panel() {
        let mut world = World::new();
        let me = world.spawn_pivot(Place::default());
        // Use the real kinematic mounting without the texture bake.
        let mut mesh = Mesh::new();
        mesh.add_box(Vec3::ZERO, [1., 1., 0.036], rgb(88, 52, 33))
            .unwrap();
        let panel = mesh.prepare();
        let set = || Set {
            leaves: [panel.clone(), panel.clone()],
            surround: None,
        };
        let mut doors = Doors {
            town: set(),
            mine: set(),
            barrow: set(),
            permanent: vec![],
            streamed: BTreeMap::new(),
            walkers: vec![],
            opened: 0,
            closed: 0,
        };
        for x in [0., 3.] {
            let at = Vec3::new(x, 0., 0.);
            let site = DoorSite {
                at,
                yaw_deg: 0.,
                width: 1.28,
                height: 2.4,
            };
            doors
                .permanent
                .push(Door::spawn(&mut world, site, &doors.town).unwrap());
        }
        world.tick_physics(1. / 60.);
        let at = Vec3::new(0., 0., -2.);
        let clicked = world
            .cast_ray_ignoring(at + Vec3::Y * 1.25, Vec3::Z, 4., me)
            .unwrap()
            .entity
            .unwrap();
        assert_eq!(
            doors.request(&world, me, at, Some(clicked)),
            Some(Intent::OpenDoor([0.; 3]))
        );
        assert!(doors.request(&world, me, at, Some(me)).is_none());
        assert!(doors.request(&world, me, at * 3., Some(clicked)).is_none());
        world
            .add_collider_box(Place::new(0., 1., -1.), Vec3::new(1., 1., 0.1))
            .unwrap();
        world.tick_physics(1. / 60.);
        assert!(doors.request(&world, me, at, Some(clicked)).is_none());
    }
    #[test]
    fn hinge_stays_put_and_a_second_walker_holds_the_door() {
        for width in [1.05, 1.9, 4.8] {
            let site = DoorSite {
                at: Vec3::ZERO,
                yaw_deg: 37.,
                width,
                height: 2.4,
            };
            let n = if width > 1.6 { 2 } else { 1 };
            let mut s = Swing::default();
            // Standing on either side cannot start an opening, even with a pet.
            for _ in 0..120 {
                assert!(!s.step(None, true, 1. / 60.));
            }
            assert_eq!(s.fraction, 0.);
            for side in [1., -1.] {
                for _ in 0..26 {
                    s.step(Some(side), false, 1. / 60.);
                }
                assert_eq!(s.fraction, 1.);
                assert_eq!(s.toward, -1.);
                for i in 0..n {
                    let hinge = |state: &Swing| {
                        let m = state.pose(&site, i, n).to_matrix();
                        m.w_axis.truncate()
                            + m.x_axis.truncate().normalize()
                                * width
                                * (if i == 0 { -0.5 } else { 0.5 })
                                / n as f32
                    };
                    assert!(hinge(&s).distance(hinge(&Swing::default())) < 0.001);
                }
            }
            for _ in 0..180 {
                s.step(None, true, 1. / 60.);
            }
            s.step(None, false, 1.);
            assert_eq!(s.fraction, 1.);
            for _ in 0..80 {
                s.step(None, false, 1. / 60.);
            }
            assert_eq!(s.fraction, 0.);
            s.step(Some(-1.), false, 0.1);
            assert_eq!(s.toward, 1.);
        }
    }
}
