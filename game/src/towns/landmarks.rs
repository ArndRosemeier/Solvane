//! Landmarks belong to their town. Build on its worker, add a slice per
//! frame, and keep every handle in the same eviction list as the houses.

use super::{DoorSite, Here};
use engine::prelude::*;
use engine::settlement::solids::SolidBox;
use engine::settlement::town::TownPlan;
use solvane_areas::continent::Continent;

mod brambleford;
mod grom_vash;
mod valenport;

pub(crate) use brambleford::{clears, towpath};

// One frame for all cross beams, stringers, rail spans and inclined colliders.
// a and b are on the centreline. Lift is measured normal to the span.
pub(crate) fn span(a: Vec3, b: Vec3, lift: f32) -> Place {
    let d = b - a;
    let mut p = Place::default()
        .with_yaw_deg(d.x.atan2(d.z).to_degrees())
        .with_pitch_deg(-d.y.atan2(d.x.hypot(d.z)).to_degrees());
    p.position = (a + b) * 0.5 + p.to_matrix().transform_vector3(Vec3::Y * lift);
    p
}

pub(crate) fn beam(m: &mut Mesh, a: Vec3, b: Vec3, size: f32, color: Color) -> EngineResult<()> {
    let frame = span(a, b, 0.0);
    let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| frame.to_matrix().transform_vector3(v));
    let half = Vec3::new(size, size, a.distance(b) + 0.015) * 0.5;
    crate::dungeon::add_turned_box(m, frame.position, axes, half, color)
}

/// Mutate only via Art::add, Art::solid and Art::wheel during preparation,
/// then drain via Art::spawn_some. Neither callers nor recipes own handles.
#[derive(Default)]
pub(crate) struct Art {
    meshes: Vec<(PreparedMesh, Place, f32)>,
    solids: Vec<(Place, Vec3)>,
    pub(crate) lamps: Vec<Vec3>,
    pub(crate) doors: Vec<DoorSite>,
}

impl Art {
    pub(super) fn prepare(
        id: &str,
        plan: &TownPlan,
        land: &Continent,
    ) -> EngineResult<Option<Self>> {
        let mut art = Self::default();
        match id {
            "valenport" => valenport::build(plan, land, &mut art)?,
            "grom_vash" => grom_vash::build(plan, land, &mut art)?,
            "brambleford" => brambleford::build(plan, land, &mut art)?,
            _ => return Ok(None),
        }
        Ok(Some(art))
    }

    pub(crate) fn add(&mut self, mesh: Mesh, place: Place) {
        self.meshes.push((mesh.prepare(), place, 0.));
    }

    pub(crate) fn solid(&mut self, place: Place, half: Vec3) {
        self.solids.push((place, half));
    }

    fn wheel(&mut self, mesh: Mesh, place: Place, degrees_per_sec: f32) {
        self.meshes.push((mesh.prepare(), place, degrees_per_sec));
    }

    pub(super) fn cover(&self) -> impl Iterator<Item = SolidBox> + '_ {
        self.solids.iter().map(|(p, h)| SolidBox {
            center: p.position.to_array().map(f64::from),
            half: h.to_array().map(f64::from),
            yaw_deg: p.yaw_degrees.into(),
            pitch_deg: -f64::from(p.pitch_degrees),
        })
    }

    pub(super) fn spawn_some(
        &mut self,
        world: &mut World,
        here: &mut Here,
        limit: usize,
    ) -> EngineResult<bool> {
        if !self.solids.is_empty() {
            for _ in 0..limit.max(1) {
                let Some((p, h)) = self.solids.pop() else {
                    break;
                };
                here.spawned.solids.push(world.add_collider_box(p, h)?);
            }
            return Ok(false);
        }
        if let Some((mesh, place, speed)) = self.meshes.pop() {
            let id = world.place_prepared(mesh, place)?;
            here.spawned.panes.push(id);
            if speed != 0. {
                here.wheels.push(Wheel { id, place, speed });
            }
        }
        Ok(self.meshes.is_empty())
    }
}

/// Mutate only via Wheel::advance while the owning town is drawn.
pub(super) struct Wheel {
    id: EntityId,
    place: Place,
    speed: f32,
}

impl Wheel {
    pub(super) fn advance(&mut self, world: &mut World, dt: f32) -> EngineResult<()> {
        self.place.roll_degrees = (self.place.roll_degrees + self.speed * dt).rem_euclid(360.);
        world.set_place(self.id, self.place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn landmark_solids_feed_both_sight_and_movement() {
        let mut art = Art::default();
        let p = Place::new(1., 2., 3.).with_yaw_deg(72.).with_pitch_deg(23.);
        art.solid(p, Vec3::new(4., 5., 6.));
        let b = art.cover().next().unwrap();
        assert_eq!(b.center, [1., 2., 3.]);
        assert_eq!(b.half, [4., 5., 6.]);
        assert_eq!((b.yaw_deg, b.pitch_deg), (72., -23.));
        for src in [
            include_str!("landmarks/brambleford.rs"),
            include_str!("landmarks/valenport.rs"),
            include_str!("landmarks/grom_vash.rs"),
            include_str!("../pineward.rs"),
        ] {
            assert!(!src.contains("add_collider_box(") && !src.contains("place_prepared("));
        }
    }

    #[test]
    #[ignore = "slow: builds Veridia and the three actual town plans"]
    fn veridia_landmarks_have_solid_roots_and_open_approaches() {
        use crate::towns::MapTowns;
        use solvane_areas::{pockets::PocketPlan, Area};
        use std::sync::Arc;
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let area = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let land = crate::land::game_continent(&data, area, 8.).unwrap();
        let pockets = PocketPlan::load(&data, "veridia", &land).unwrap();
        let land = Arc::new(land.with_pockets(Arc::new(pockets)));
        let towns = MapTowns::new(land.clone());
        for (name, min_parts, min_solids) in [
            ("brambleford", 8, 6),
            ("grom_vash", 8, 7),
            ("valenport", 12, 27),
        ] {
            let town = towns.plan_of(name).unwrap();
            let art = Art::prepare(name, &town.plan, &land).unwrap().unwrap();
            println!(
                "{name}: {} parts, {} solids",
                art.meshes.len(),
                art.solids.len()
            );
            assert!(
                art.meshes.len() >= min_parts && art.cover().count() >= min_solids,
                "{name}"
            );
            assert_eq!(
                art.meshes.iter().filter(|(_, _, s)| *s != 0.).count(),
                usize::from(name == "brambleford")
            );
            let doors = crate::towns::InsideLights::of(&town.plan).doors;
            assert!(!doors.is_empty());
            for (p, h) in &art.solids {
                assert!(h.min_element() > 0. && p.position.is_finite());
                let local = p.to_matrix().inverse();
                for door in &doors {
                    let (u, v) = door.yaw_deg.to_radians().sin_cos();
                    for d in [0., 1., 2., 3.] {
                        let at = door.at + Vec3::Y - Vec3::new(u, 0., v) * d;
                        let v = local.transform_point3(at).abs() - *h;
                        assert!(v.max_element() > 0.5, "{name}: entrance at {at:?} blocked");
                    }
                }
            }
        }
    }
}
