//! Diving with the mouse, all of it: the camera's look, the host's orders and
//! Engine's swimmer in 20 m of water, frame by frame.

use super::*;
use solvane_game::host::{Motion, OpenGround};

const DT: f32 = 1.0 / 60.0;
/// The surface, over the world's own floor at 0.
const TOP_M: f32 = 20.0;

struct Swim {
    world: World,
    host: Host,
    who: PlayerId,
    me: EntityId,
    cam: Cam,
    /// The camera's last eye, the most it moved in a frame, and how far the
    /// diver was at most from the middle of the view (degrees, up or down).
    eye: Option<Vec3>,
    jump_m: f32,
    off_deg: f32,
}

impl Swim {
    fn new() -> Swim {
        let mut world = World::new();
        world.set_water_level(Some(WaterLevel::new(|_, _| Some(TOP_M))));
        let me = world.spawn_pivot(Place::new(0.0, TOP_M - 1.3, 0.0));
        world.add_character(me, walker(1.0)).unwrap();
        let mut host = Host::new(crate::test_rules(), OpenGround, "Bay", vec![]);
        let who = host.join("diver", [0.0, TOP_M - 1.3, 0.0], 0.0);
        Swim { world, host, who, me, cam: Cam::new(-16.0, 0.0), eye: None, jump_m: 0.0, off_deg: 0.0 }
    }

    /// `s` seconds with the forward key held or not; the feet after them.
    fn go(&mut self, forward: f32, s: f32) -> Vec3 {
        let who = self.who;
        self.host.apply_intent(who, Intent::Move { forward, right: 0.0 });
        for _ in 0..(s / DT) as usize {
            self.host.apply_intent(who, Intent::SwimAim(self.cam.aim));
            let order = self.host.move_order(who).unwrap();
            self.world.walk(self.me, Vec3::from_array(order.velocity)).unwrap();
            self.world.tick_physics(DT);
            let state = self.world.character(self.me).unwrap();
            self.host.report_motion(
                who,
                Motion {
                    feet: state.feet.to_array(),
                    velocity: state.velocity.to_array(),
                    swimming: state.swimming,
                    under: state.head_under,
                    ..Motion::default()
                },
            );
            self.cam.body(state.feet.y, &state, DT);
            self.cam.place(&mut self.world, self.me, state.feet, DT);
            self.watch(state.feet);
        }
        self.world.character(self.me).unwrap().feet
    }

    /// The mouse looks `deg` up or down within half a second, swimming on.
    fn look(&mut self, deg: f32) {
        for _ in 0..30 {
            self.cam.look(deg / 30.0);
            self.go(1.0, DT * 1.5);
        }
    }

    fn watch(&mut self, feet: Vec3) {
        let view = self.world.camera();
        let eye = view.eye();
        assert!((eye.y - TOP_M).abs() > 0.29, "the waterline cuts the view: {eye}");
        if let Some(last) = self.eye.replace(eye) {
            self.jump_m = self.jump_m.max(last.distance(eye));
        }
        let to = feet + Vec3::Y - eye;
        let down = |v: Vec3| v.y.atan2(v.x.hypot(v.z)).to_degrees();
        self.off_deg = self.off_deg.max((down(to) - down(view.target() - eye)).abs());
    }
}

/// Looking down and swimming on takes the player under and deep, with no
/// key but forward; level keeps the depth; up brings them back to the air,
/// where the look levels out. The camera follows without a leap, and the
/// diver stays in its view.
#[test]
fn the_mouse_takes_a_swimmer_down_and_up_again() {
    let mut s = Swim::new();
    let top = s.go(1.0, 1.0).y;
    assert!(top > TOP_M - 1.6 && !s.cam.dived, "level swims on top: {top}");
    s.look(-45.0);
    let deep = s.go(1.0, 3.0).y;
    assert!(deep < top - 4.0 && s.cam.dived, "{top} to {deep}");
    s.look(45.0);
    let after = s.go(1.0, 0.5).y;
    let level = s.go(1.0, 2.0).y;
    assert!((level - after).abs() < 0.2, "level keeps the depth: {after} to {level}");
    s.look(45.0);
    let up = s.go(1.0, 5.0).y;
    assert!((up - top).abs() < 0.1 && !s.cam.dived, "{up}");
    assert_eq!(s.cam.aim, 0.0, "the look levels out at the air");
    assert!(s.jump_m < 0.8, "the eye leapt {} m", s.jump_m);
    // The view reaches 27 degrees up and down from its middle.
    assert!(s.off_deg < 26.0, "the diver was {} degrees off", s.off_deg);
    assert_eq!(s.cam.pitch, -16.0, "the look on land is as it was");
}

/// Coming up with the look still down (no key held: the water lifts) does
/// not dive again at the next stroke; moving the mouse there does.
#[test]
fn floating_up_levels_the_look_and_the_mouse_takes_it_back() {
    let mut s = Swim::new();
    s.go(1.0, 0.5);
    s.cam.look(-40.0);
    s.go(1.0, 1.0);
    assert!(s.cam.dived);
    s.go(0.0, 5.0);
    assert!(!s.cam.dived);
    s.go(1.0, 1.0);
    assert!(!s.cam.dived && s.cam.aim == 0.0);
    // Only looking down stays on top, and the look stays where it is put.
    s.cam.look(-30.0);
    s.go(0.0, 1.0);
    assert!(!s.cam.dived && s.cam.aim == -30.0);
    s.go(1.0, 1.0);
    assert!(s.cam.dived);
}
