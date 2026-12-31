//! When a winged body flies. It fights standing on the ground, like any other:
//! its wings only carry it somewhere, on a flight the host leads
//! (`host_flight.rs`) or over a long stretch to its foe or back home, with room
//! to spread them. Every seat decides the second for itself from what it sees.
use crate::encounters::ModelLook;
use crate::host::{Host, Mob};
use engine::prelude::Vec3;
use solvane_base::flat;

/// It takes off for no less than this, and comes down this far from the end of
/// its way, so that it stands when it gets there.
const TAKE_OFF_M: f32 = 14.0;
const COME_DOWN_M: f32 = 6.0;
/// Slower than this it stands on its feet.
const AFLOAT_MPS: f32 = 2.0;
/// How far its wings reach to either side, over its height.
const SPAN: f32 = 1.4;
/// How soon it is level again, or points down (a second).
const LEVELS: f32 = 3.0;

/// Whether one body is on the wing now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wings {
    spread: bool,
    /// How far its nose is up (degrees).
    nose_deg: f32,
}

impl Wings {
    /// `speed`: how fast the body gets ahead (m/s); `tall_m`: its height.
    pub fn carry(&mut self, host: &Host, m: &Mob, look: &ModelLook, speed: f32, tall_m: f32) -> bool {
        self.spread = look.aloft.is_some()
            && (m.aloft
                || (long_way(way_left(host, m), speed, self.spread) && room(host, m, tall_m * SPAN)));
        self.spread
    }

    /// Its pitch for a place: `up` over the land it points the way it goes (`way`, m/s).
    pub fn tilt(&mut self, way: Vec3, up: bool, dt: f32) -> f32 {
        let steep = way.y.atan2(way.with_y(0.0).length().max(4.0)).to_degrees().clamp(-55.0, 25.0);
        let to = if up { steep } else { 0.0 };
        self.nose_deg += (to - self.nose_deg) * (1.0 - (-LEVELS * dt).exp());
        if self.nose_deg.abs() < 0.05 { 0.0 } else { -self.nose_deg }
    }
}

fn long_way(left_m: f32, speed: f32, flying: bool) -> bool {
    speed > AFLOAT_MPS && left_m > if flying { COME_DOWN_M } else { TAKE_OFF_M }
}

/// How far it still has to go: home, or to whoever it fights.
fn way_left(host: &Host, m: &Mob) -> f32 {
    let u = host.fight().unit(m.unit);
    match u.target() {
        _ if m.returning => flat::dist(m.feet, m.home),
        Some(foe) if u.engaged() => flat::dist(m.feet, host.fight().unit(foe).pos()),
        _ => 0.0,
    }
}

/// Room for its wings on both sides (none in a passage).
fn room(host: &Host, m: &Mob, reach_m: f32) -> bool {
    [-90.0, 90.0]
        .iter()
        .all(|side| host.fight().open_between(m.feet, flat::ahead(m.feet, m.yaw_deg + side, reach_m)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_points_down_as_it_comes_down_and_is_level_on_its_feet() {
        let mut w = Wings::default();
        assert_eq!(w.tilt(Vec3::NEG_Y * 9.0, false, 0.1), 0.0);
        let down = (0..60).map(|_| w.tilt(Vec3::new(20.0, -20.0, 0.0), true, 1.0 / 60.0)).last().unwrap();
        assert!((down - 45.0).abs() < 4.0, "{down}");
        assert_eq!((0..240).map(|_| w.tilt(Vec3::ZERO, false, 1.0 / 60.0)).last(), Some(0.0));
    }

    #[test]
    fn it_flies_a_long_way_and_never_on_the_spot() {
        assert!(long_way(20., 6., false));
        assert!(!long_way(10., 6., false), "a short way is walked");
        assert!(long_way(10., 6., true) && !long_way(5., 6., true), "it lands before its foe");
        assert!(!long_way(20., 0., true), "standing still it stands on the ground");
    }
}
