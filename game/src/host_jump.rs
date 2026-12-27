//! A jump from dry ground can earn one more spring in the air. A step off
//! an edge, a wall kick, a swim and a lift never start that sequence.

use super::{Avatar, Fight, Motion, Refused, TELEPORT_M};
use solvane_base::flat;

/// Takeoff uses Engine's normal jump. A spring tops up upward velocity in flight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Jump {
    Takeoff(f32),
    Spring(f32),
}

/// Mutate only via Avatar::request_jump, Avatar::take_jump and JumpState::report.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct JumpState {
    pending: bool,
    /// Ground height of a jump still eligible for one spring.
    launch: Option<f32>,
}

impl JumpState {
    pub(super) fn report(&mut self, old: [f32; 3], was_grounded: bool, m: &Motion) {
        let Some(y) = self.launch else { return };
        // The frame in which Engine receives a jump can still report standing
        // on the same spot. A real landing or any interrupted ascent disarms it.
        if (m.grounded && (!was_grounded || (m.feet[1] - y).abs() > f32::EPSILON))
            || m.feet[1] < y
            || m.swimming
            || m.climb.holding()
            || flat::dist(old, m.feet) > TELEPORT_M
        {
            self.launch = None;
        }
    }
}

impl Avatar {
    fn can_spring(&self, fight: &Fight) -> bool {
        !self.ride.in_saddle()
            && !self.swim.swimming
            && !self.climb.holding()
            && !self.grip.slipping
            && self.forced.is_none()
            && !fight.passages().covers(self.feet)
            && !fight.unit(self.unit).engaged()
            && fight.can_follow(self.unit)
            && fight.has_tag(self.unit, "air_step")
    }

    fn can_take_off(&self, fight: &Fight) -> bool {
        self.grounded
            || self.climb.climbing
            || fight.passages().ceiling(self.feet).is_some()
            || (self.swim.swimming && !self.swim.under && self.forward > 0.0)
    }

    pub(super) fn request_jump(&mut self, fight: &Fight) -> Result<(), Refused> {
        if self.dead_since.is_some() {
            return Err(Refused::Dead);
        }
        if self.can_take_off(fight) || (self.jump.launch.is_some() && self.can_spring(fight)) {
            self.jump.pending = true;
        } else if !self.swim.swimming {
            return Err(Refused::InTheAir);
        }
        // In open water Space rises (Intent::Rise).
        Ok(())
    }

    pub(super) fn take_jump(&mut self, fight: &Fight, speed: f32, boots: f32) -> Option<Jump> {
        if self.jump.launch.is_some() && !self.can_spring(fight) {
            self.jump.launch = None;
        }
        if !std::mem::take(&mut self.jump.pending) || self.grip.slipping {
            return None;
        }
        if self.can_take_off(fight) {
            self.jump.launch = (self.grounded && self.can_spring(fight)).then_some(self.feet[1]);
            Some(Jump::Takeoff(speed * boots))
        } else {
            // No spring from an ordinary fall. Never reset peak_y, so the
            // whole fall still counts even after a spring beside a cliff.
            self.jump
                .launch
                .take()
                .filter(|y| self.feet[1] > *y)
                .map(|_| Jump::Spring(speed))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Event, Host, Kit, OpenGround};
    use crate::intent::{Intent, PlayerId};

    fn send(h: &mut Host, who: PlayerId) -> Option<Jump> {
        h.apply_intent(who, Intent::Jump);
        h.move_order(who).unwrap().jump
    }

    fn at(h: &mut Host, who: PlayerId, y: f32, grounded: bool) {
        h.report_motion(
            who,
            Motion {
                feet: [0., y, 0.],
                grounded,
                ..Default::default()
            },
        );
    }

    fn activated() -> (Host, PlayerId) {
        let r = solvane_rules::test_rules();
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let who = h
            .join_as("Rain", Kit::new("monk", "human", 25), [0.; 3], 0.)
            .unwrap();
        h.apply_intent(who, Intent::UseAbility("cloud_step".into()));
        h.tick();
        assert!(h.fight().has_tag(h.player(who).unwrap().unit, "air_step"));
        (h, who)
    }

    #[test]
    fn cloud_step_needs_a_trained_toggle_and_a_fresh_ground_jump() {
        let (mut h, who) = activated();
        let other = h
            .join_as("Lo", Kit::new("monk", "human", 25), [0.; 3], 0.)
            .unwrap();
        assert!(matches!(send(&mut h, other), Some(Jump::Takeoff(_))));
        at(&mut h, other, 1., false);
        assert!(send(&mut h, other).is_none());
        at(&mut h, who, -1., false);
        assert!(send(&mut h, who).is_none(), "walked off a ledge");
        at(&mut h, who, 0., true);
        let speed = h.speeds().jump_mps;
        assert!(matches!(send(&mut h, who), Some(Jump::Takeoff(_))));
        at(&mut h, who, 0., true); // same frame
        at(&mut h, who, 1., false);
        assert_eq!(send(&mut h, who), Some(Jump::Spring(speed)));
        at(&mut h, who, 2., false);
        assert!(send(&mut h, who).is_none(), "one spring only");
        at(&mut h, who, -18., true);
        assert!(h.take_events().iter().any(|e| matches!(e.event,
            Event::Landed { who: id, fall_m } if id == who && (fall_m - 20.).abs() < 1e-4)));
        assert!(matches!(send(&mut h, who), Some(Jump::Takeoff(_))));
        at(&mut h, who, -17., false);
        h.fight.engage();
        assert!(send(&mut h, who).is_none(), "a fight interrupts the spring");
    }

    #[test]
    fn cloud_step_waits_for_a_lesson_and_survives_a_guest_resync_mid_jump() {
        use crate::host::{Publisher, XpFrom};
        let r = solvane_rules::test_rules();
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let who = h
            .join_as("Rain", Kit::new("monk", "human", 24), [0.; 3], 0.)
            .unwrap();
        h.grant_xp(who, r.xp_to_next(24), XpFrom::Quest { id: "step".into() });
        let unit = h.player(who).unwrap().unit;
        assert!(h.player(who).unwrap().kit.untrained.contains("cloud_step"));
        assert!(h.fight().unit(unit).ability("cloud_step").is_none());
        h.bench_teach(who, "cloud_step").unwrap();
        h.apply_intent(who, Intent::UseAbility("cloud_step".into()));
        h.tick();
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.);
        let mirror =
            || Host::from_snapshot(r, OpenGround, "Downs", vec![], None, &snap, who).unwrap();
        let mut guest = mirror();
        guest.move_order(who); // placement on arrival
        assert!(matches!(send(&mut guest, who), Some(Jump::Takeoff(_))));
        at(&mut guest, who, 1., false);
        let mut refreshed = mirror();
        refreshed.keep_local(&guest, who);
        assert!(matches!(send(&mut refreshed, who), Some(Jump::Spring(_))));
        let mut again = mirror();
        again.keep_local(&refreshed, who);
        assert!(send(&mut again, who).is_none());
    }

    #[test]
    fn cloud_step_cannot_be_saved_for_a_later_fall_or_a_swim() {
        let (mut h, who) = activated();
        for swim in [true, false] {
            at(&mut h, who, 0., true);
            assert!(matches!(send(&mut h, who), Some(Jump::Takeoff(_))));
            h.report_motion(
                who,
                Motion {
                    feet: [0., 1., 0.],
                    swimming: swim,
                    ..Default::default()
                },
            );
            at(&mut h, who, if swim { 1. } else { -1. }, false);
            assert!(send(&mut h, who).is_none());
        }
        let source = include_str!("play_loop.rs");
        assert!(!source.contains("world.push_character("));
        assert!(source.contains("player_motion::jump("));
    }
}
