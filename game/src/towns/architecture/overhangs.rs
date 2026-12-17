//! Reserve overhead space in the same order as the street is built. The
//! cross-street services have priority, then the houses in stable plot order.
//! Local XZ coordinates keep the same precision as the building meshes.
use engine::{
    prelude::Vec3,
    settlement::{
        geom2::polys_meet,
        town::{TownBuilding, TownPlan},
    },
};

#[derive(Default)]
pub(super) struct Overhangs<'a> {
    centre: [f64; 2],
    plots: &'a [TownBuilding],
    reserved: Vec<[f64; 8]>,
}

fn footprint(p: Vec3, u: Vec3, v: Vec3) -> [f64; 8] {
    let corners = [p - u - v, p + u - v, p + u + v, p - u + v];
    std::array::from_fn(|i| corners[i / 2][(i % 2) * 2] as f64)
}

impl<'a> Overhangs<'a> {
    pub fn new(plan: &'a TownPlan) -> Self {
        Self {
            centre: plan.centre,
            plots: &plan.buildings,
            ..Self::default()
        }
    }

    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.reserved.len()
    }

    pub fn reserve(&mut self, centre: Vec3, half: Vec3, depth: Vec3) {
        self.reserved.push(footprint(centre, half, depth));
    }

    /// Reject a bay if even the edge of its roof would cut through another
    /// house or an earlier projection. Only the supporting house is exempt.
    pub fn claim(&mut self, owner: usize, centre: Vec3, half: Vec3, depth: Vec3) -> bool {
        let local = footprint(centre, half, depth);
        if self.reserved.iter().any(|other| polys_meet(&local, other)) {
            return false;
        }

        let world: [_; 8] = std::array::from_fn(|i| local[i] + self.centre[i % 2]);
        if self
            .plots
            .iter()
            .any(|b| b.id != owner && polys_meet(&world, &b.poly))
        {
            return false;
        }
        self.reserved.push(local);
        true
    }
}

#[test]
fn reservations_follow_the_turn_of_the_street() {
    let mut space = Overhangs::default();
    let u = (Vec3::X + Vec3::Z).normalize();
    let v = (Vec3::X - Vec3::Z).normalize();
    space.reserve(Vec3::ZERO, u * 4., v);
    assert!(!space.claim(1, 3. * u, v, u));
    assert!(space.claim(1, 3. * v, v, u));
    assert!(!space.claim(2, 3. * v, Vec3::X, Vec3::Z));
}
