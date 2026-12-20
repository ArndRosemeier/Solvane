//! Jump edges and held rise are already host inputs. The host chooses the
//! applicable field. Engine still sweeps the capsule against every floor.
use engine::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ride {
    pub ceiling: f32,
    pub pulse: bool,
    pub held: bool,
}

impl Ride {
    fn speed(self, height: f32, fall: f32) -> f32 {
        // A tap coasts for about a second under normal gravity. Releasing
        // after a sustained climb gives the same arc. Brake at the crown.
        let up = if self.held || self.pulse {
            9.
        } else {
            fall.max(-2.65)
        };
        up.min(((self.ceiling - height) * 3.2).max(0.))
    }

    pub fn apply(self, world: &mut World, id: EntityId) -> EngineResult<()> {
        if let Some(state) = world.character(id) {
            let v = self.speed(state.feet.y, state.fall.y);
            world.push_character(id, Vec3::Y * (v - state.fall.y))?;
        }
        Ok(())
    }
}

#[test]
fn from_a_fall_to_the_crown_and_back() {
    for fps in [15, 30, 60, 144] {
        let dt = 1. / fps as f32;
        let mut ride = Ride {
            ceiling: 50.,
            held: false,
            pulse: true,
        };
        let (mut y, mut v) = (2., -30.);
        for frame in 0..fps * 10 {
            ride.pulse = frame == 0 || frame == fps;
            ride.held = frame >= fps * 2;
            v = ride.speed(y, v) - 9.81 * dt;
            y += v * dt;
            if frame == fps * 2 {
                assert!(y > 8.);
            }
            assert!(y <= 50.);
        }
        assert!(y > 49.);
        ride.held = false;
        for _ in 0..fps * 2 {
            v = ride.speed(y, v) - 9.81 * dt;
            y += v * dt;
        }
        assert!((42. ..46.).contains(&y));
    }
}
