//! The body of a beast that swims under a pool while its lurker does its work (`host_lurker.rs`):
//! it slides off its shore into the water and lies deep, and comes ashore when somebody gets near
//! its home. The host has it at home all the time.
use engine::ease::smoothstep;
use engine::prelude::*;
use solvane_base::flat;

/// How fast it goes between its home and the water (m/s).
const SLIDES_MPS: f32 = 7.;

/// How far one body is on its way under.
#[derive(Default)]
pub struct Diving {
    /// Where it dives, and how far it is on the way there (0 at home, 1 under).
    under: Option<(Vec3, f32)>,
}

impl Diving {
    /// The place of the body whose feet the host has at `place`. `under`: where it lies now, unless it is at home.
    pub fn pose(&mut self, under: Option<[f32; 3]>, place: Place, dt: f32) -> Place {
        let home = place.position;
        let (deep, t) = match (under, self.under) {
            // Whoever comes into sight of the water finds it under already.
            (Some(at), None) if dt <= 0. => (Vec3::from_array(at), 1.),
            (Some(at), before) => (Vec3::from_array(at), before.map_or(0., |b| b.1)),
            (None, Some(b)) => b,
            (None, None) => return place,
        };
        let step = SLIDES_MPS * dt / home.distance(deep).max(1.);
        let t = if under.is_some() { (t + step).min(1.) } else { t - step };
        if t <= 0. {
            self.under = None;
            return place;
        }
        self.under = Some((deep, t));
        let mut p = home.lerp(deep, t);
        p.y = home.y + (deep.y - home.y) * smoothstep(0.35, 1., t);
        // It comes out head first, and turns the way it lay only at the end.
        let way = if under.is_some() { deep - home } else { home - deep };
        let yaw = place.yaw_degrees + engine::angle::turn_deg(place.yaw_degrees, flat::yaw_of(way)) * smoothstep(0., 0.3, t);
        Place { position: p, ..place }.with_yaw_deg(yaw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_under_and_comes_home_without_a_jump() {
        let (home, under) = (Place::new(0., 0., 0.).with_yaw_deg(70.), [15., -4., -3.]);
        let mut d = Diving::default();
        let mut last = home.position;
        let mut follow = |d: &mut Diving, to: Option<[f32; 3]>| {
            for _ in 0..180 {
                let p = d.pose(to, home, 1. / 60.).position;
                assert!(p.distance(last) < 0.3, "it jumps from {last} to {p}");
                last = p;
            }
            last
        };
        assert!(follow(&mut d, Some(under)).distance(Vec3::from_array(under)) < 0.01);
        assert_eq!(follow(&mut d, None), home.position);
    }
}
