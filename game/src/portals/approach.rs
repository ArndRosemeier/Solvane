//! Dissolve the scenery around the aperture during the last stride. This
//! is visual only. If the step stops short, hand the view straight back.
use super::*;

const STRIDE_M: f32 = 0.8;
const RELEASE_S: f32 = 0.15;

#[derive(Default)]
pub(super) struct Approach {
    last: Option<Vec3>,
    amount: f32,
}

impl Approach {
    fn advance(&mut self, distance: f32, inward: bool, dt: f32) -> f32 {
        let near = (1. - distance / STRIDE_M).clamp(0., 1.);
        self.amount = if inward {
            near
        } else {
            (self.amount - dt / RELEASE_S).clamp(0., near)
        };
        self.amount
    }
}

impl Portals {
    /// Called after clear_view, with the final follow camera. A crossing
    /// itself starts only in board(), never from a proximity test.
    pub fn approach(&mut self, world: &World, frame: &Frame, feet: Vec3, now: f32) {
        if self.travelling() {
            self.approach = Approach::default();
            return;
        }
        let Some(last) = self.approach.last.replace(feet) else {
            return;
        };
        let size = &self.looks.doorway;
        for s in &self.shown {
            if s.door.look == DoorLook::Cave || s.closing.is_some() || now - s.born < size.open_s {
                continue;
            }
            for (i, end) in s.ends.iter().enumerate() {
                let offset = feet + Vec3::Y - end.mid;
                if end.obscured || offset.length_squared() > s.size.0 * s.size.0 {
                    continue;
                }
                let normal = Vec3::new(end.yaw.to_radians().sin(), 0., end.yaw.to_radians().cos());
                let d = normal.dot(offset);
                if d.abs() >= STRIDE_M
                    || (s.door.look == DoorLook::Embassy && d < 0.)
                    || offset.dot(Vec3::Y.cross(normal)).abs() >= 0.45 * s.size.0
                    || offset.y.abs() >= 0.5 * s.size.1
                {
                    continue;
                }
                let camera = world.camera();
                let forward = (camera.target() - camera.eye()).normalize_or_zero();
                let facing = forward.dot((end.mid - camera.eye()).normalize_or_zero()) > 0.8;
                let inward = (last - feet).dot(normal) * d.signum() > 0.0001;
                let amount = self.approach.advance(d.abs(), facing && inward, frame.dt);
                if amount > 0. {
                    if let Some(p) = self.looks.journeys.passage(&s.door, i == 1) {
                        let entry = flight::Entry::new(camera, end.mid, end.yaw, size.width_m);
                        flight::View::new(&self.flight_shader, entry, size, p)
                            .paint(&frame.ui, frame.time, 0., 0., amount);
                    }
                }
                return;
            }
        }
        self.approach.amount = 0.;
    }
}

/// A walking approach for the calibration camera.
pub(super) fn coverage(t: f32) -> f32 {
    (1. + t * 4. / STRIDE_M).clamp(0., 1.)
}

#[test]
fn the_approach_is_reversible_and_never_holds_a_stationary_player() {
    let mut a = Approach::default();
    assert_eq!(a.advance(STRIDE_M, false, 0.01), 0.);
    assert_eq!(a.advance(STRIDE_M * 0.5, true, 0.01), 0.5);
    assert!(a.advance(0.01, true, 0.01) > 0.98);
    assert!(a.advance(STRIDE_M * 0.5, false, 0.01) <= 0.5);
    assert_eq!(a.advance(0.01, false, RELEASE_S), 0.);
}
