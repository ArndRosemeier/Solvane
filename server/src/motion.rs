//! Where a body is and where it is going: what a position update carries,
//! how far ahead it may be guessed, when the guess has drifted enough to
//! send again, and how a client shows it smoothly between updates.
//!
//! A unit that stands still, or walks straight on at a steady pace, is
//! guessed right by its last update, so the server sends it again only when
//! it turns, changes pace or stops ([`Drift`]), and at least every
//! `max_age_s` to keep slopes and steps honest.

use solvane_base::angle::turn_deg;
use solvane_base::flat;
use crate::wire::{speed_byte, Reader, Wire, WireError, Writer};

/// A body's place and movement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// Feet, in metres (Y up).
    pub pos: [f32; 3],
    /// Where it faces, degrees (0 faces +Z, 90 faces +X: Engine's yaw).
    pub yaw_deg: f32,
    /// Where it moves, degrees (differs from `yaw_deg` when it strafes or backs off).
    pub heading_deg: f32,
    /// How fast it moves along `heading_deg`, m/s (0 when it stands).
    pub speed: f32,
}

impl Motion {
    /// Standing at `pos`, facing `yaw_deg`.
    pub fn standing(pos: [f32; 3], yaw_deg: f32) -> Self {
        Motion {
            pos,
            yaw_deg,
            heading_deg: yaw_deg,
            speed: 0.0,
        }
    }

    /// Where it will be after `dt` seconds if nothing changes. Height stays:
    /// the client puts the feet on its own ground.
    pub fn predict(&self, dt: f32) -> [f32; 3] {
        let (s, c) = self.heading_deg.to_radians().sin_cos();
        let d = self.speed * dt;
        [self.pos[0] + s * d, self.pos[1], self.pos[2] + c * d]
    }

    /// This motion as the client will read it: written relative to `anchor`
    /// and read back. The server remembers this, not the exact value, so the
    /// drift test compares what the client really has.
    pub fn as_sent(&self, anchor: [f32; 3]) -> Motion {
        let mut w = Writer::new();
        self.put_at(&mut w, anchor);
        let b = w.into_bytes();
        Motion::take_at(&mut Reader::new(&b), anchor).expect("our own bytes read back")
    }

    /// Written relative to `anchor` (a nearby point both sides know).
    pub fn put_at(&self, w: &mut Writer, anchor: [f32; 3]) {
        for i in 0..3 {
            w.offset(self.pos[i] - anchor[i]);
        }
        w.angle(self.yaw_deg);
        w.speed(self.speed);
        // As the reader sees it: a crawl that rounds to a stand has no heading.
        if speed_byte(self.speed) > 0 {
            w.angle(self.heading_deg);
        }
    }

    pub fn take_at(r: &mut Reader, anchor: [f32; 3]) -> Result<Motion, WireError> {
        let mut pos = [0.0; 3];
        for (i, p) in pos.iter_mut().enumerate() {
            *p = anchor[i] + r.offset()?;
        }
        let yaw_deg = r.angle()?;
        let speed = r.speed()?;
        let heading_deg = if speed > 0.0 { r.angle()? } else { yaw_deg };
        Ok(Motion {
            pos,
            yaw_deg,
            heading_deg,
            speed,
        })
    }
}

/// A motion written in full (no anchor): for a unit coming into view.
impl Wire for Motion {
    fn put(&self, w: &mut Writer) {
        for p in self.pos {
            w.f32(p);
        }
        w.f32(self.yaw_deg);
        w.f32(self.heading_deg);
        w.f32(self.speed);
    }
    fn take(r: &mut Reader) -> Result<Self, WireError> {
        Ok(Motion {
            pos: [r.f32()?, r.f32()?, r.f32()?],
            yaw_deg: r.f32()?,
            heading_deg: r.f32()?,
            speed: r.f32()?,
        })
    }
}

/// How far a client's guess may be off before the server sends again.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drift {
    /// Across the ground, metres.
    pub pos_m: f32,
    /// Up or down, metres (a jump, a fall, a flight of steps).
    pub height_m: f32,
    /// Facing or heading, degrees.
    pub angle_deg: f32,
    /// Pace, m/s.
    pub speed: f32,
    /// Sent again after this long even when the guess holds, seconds.
    pub max_age_s: f32,
    /// An update the client has not confirmed after this long is taken as
    /// lost: the server measures drift from what the client surely has.
    pub lost_after_s: f32,
}

impl Default for Drift {
    fn default() -> Self {
        Drift {
            pos_m: 0.3,
            height_m: 0.5,
            angle_deg: 10.0,
            speed: 0.5,
            max_age_s: 3.0,
            lost_after_s: 0.5,
        }
    }
}

/// The smallest difference between two angles, degrees (0 to 180).
pub fn angle_gap(a: f32, b: f32) -> f32 {
    turn_deg(a, b).abs()
}

impl Drift {
    /// Whether `now` differs enough from what the client guesses from `sent`
    /// (`age_s` seconds ago) to send it again.
    pub fn needs_update(&self, sent: &Motion, age_s: f32, now: &Motion) -> bool {
        if age_s >= self.max_age_s {
            return true;
        }
        let guess = sent.predict(age_s);
        let across = flat::dist(guess, now.pos);
        let moving = now.speed > 0.0 || sent.speed > 0.0;
        across > self.pos_m
            || (guess[1] - now.pos[1]).abs() > self.height_m
            || angle_gap(sent.yaw_deg, now.yaw_deg) > self.angle_deg
            || (sent.speed - now.speed).abs() > self.speed
            || (moving && angle_gap(sent.heading_deg, now.heading_deg) > self.angle_deg)
    }
}

/// How a client shows a body between updates: it goes on along the last
/// update's guess, and eases from where it was shown onto a new update
/// instead of jumping, unless the new place is too far (a teleport, a
/// portal), where it snaps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Smoothed {
    /// The last update and its age.
    target: Motion,
    age_s: f32,
    /// Where it was shown when that update came, and how far the easing has gone (0 to 1).
    from: [f32; 3],
    from_yaw: f32,
    blend: f32,
}

/// Easing onto a new update takes this long, seconds.
pub const EASE_S: f32 = 0.15;
/// Farther than this from where it was shown, a body snaps to its update, metres.
pub const SNAP_M: f32 = 8.0;

impl Smoothed {
    pub fn new(m: Motion) -> Self {
        Smoothed {
            target: m,
            age_s: 0.0,
            from: m.pos,
            from_yaw: m.yaw_deg,
            blend: 1.0,
        }
    }

    /// A new update arrives.
    pub fn update(&mut self, m: Motion) {
        let (shown, yaw) = self.shown();
        let far = flat::dist(shown, m.pos) > SNAP_M;
        self.target = m;
        self.age_s = 0.0;
        self.from = shown;
        self.from_yaw = yaw;
        self.blend = if far { 1.0 } else { 0.0 };
    }

    /// Time passes on the client.
    pub fn advance(&mut self, dt: f32) {
        self.age_s += dt;
        self.blend = (self.blend + dt / EASE_S).min(1.0);
    }

    /// Where to draw it now, and which way it faces.
    pub fn shown(&self) -> ([f32; 3], f32) {
        let ahead = self.target.predict(self.age_s);
        let t = solvane_base::ease::s_curve(self.blend);
        let pos = [0, 1, 2].map(|i| self.from[i] + (ahead[i] - self.from[i]) * t);
        let turn = turn_deg(self.from_yaw, self.target.yaw_deg);
        (pos, (self.from_yaw + turn * t).rem_euclid(360.0))
    }

    /// The last update itself.
    pub fn last(&self) -> &Motion {
        &self.target
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walking(x: f32, heading: f32) -> Motion {
        Motion {
            pos: [x, 10.0, 0.0],
            yaw_deg: heading,
            heading_deg: heading,
            speed: 4.0,
        }
    }

    #[test]
    fn a_straight_walk_is_guessed_and_a_turn_or_a_stop_is_sent() {
        let d = Drift::default();
        let sent = walking(0.0, 90.0);
        // Two seconds on along +X: exactly the guess.
        let on = Motion {
            pos: [8.0, 10.0, 0.0],
            ..sent
        };
        assert!(!d.needs_update(&sent, 2.0, &on));
        assert!(
            d.needs_update(
                &sent,
                3.0,
                &Motion {
                    pos: [12.0, 10.0, 0.0],
                    ..sent
                }
            ),
            "max age"
        );
        let turned = Motion {
            heading_deg: 120.0,
            yaw_deg: 120.0,
            ..on
        };
        assert!(d.needs_update(&sent, 2.0, &turned));
        let stopped = Motion { speed: 0.0, ..on };
        assert!(d.needs_update(&sent, 2.0, &stopped));
        let standing = Motion::standing([1.0, 2.0, 3.0], 45.0);
        assert!(!d.needs_update(&standing, 1.0, &standing));
        assert!(d.needs_update(
            &standing,
            0.1,
            &Motion {
                yaw_deg: 60.0,
                ..standing
            }
        ));
    }

    #[test]
    fn anchored_motion_reads_back_within_its_steps() {
        let m = Motion {
            pos: [103.27, 12.5, -48.9],
            yaw_deg: 33.0,
            heading_deg: 200.0,
            speed: 5.2,
        };
        let anchor = [64.0, 0.0, -64.0];
        let back = m.as_sent(anchor);
        for i in 0..3 {
            assert!((back.pos[i] - m.pos[i]).abs() <= crate::wire::STEP_M);
        }
        assert!(angle_gap(back.heading_deg, 200.0) < 1.0 && (back.speed - 5.2).abs() < 0.07);
        // A standing body carries no heading: 9 bytes for it near the anchor.
        let mut w = Writer::new();
        Motion::standing([70.0, 1.0, -60.0], 10.0).put_at(&mut w, anchor);
        assert!(w.len() <= 9, "{} bytes", w.len());
    }

    /// A guest was put out ("bytes left over") when anybody near them all but stood still.
    #[test]
    fn a_body_at_a_crawl_is_read_to_its_last_byte() {
        for speed in [0.0, 1e-6, 0.03, 0.0624, 0.0626, 0.2, f32::NAN] {
            let mut w = Writer::new();
            let m = Motion { heading_deg: 200.0, speed, ..Motion::standing([1.0, 2.0, 3.0], 10.0) };
            m.put_at(&mut w, [0.0; 3]);
            let b = w.into_bytes();
            let mut r = Reader::new(&b);
            Motion::take_at(&mut r, [0.0; 3]).unwrap();
            assert!(r.done(), "{speed} m/s");
        }
    }

    #[test]
    fn a_client_eases_onto_updates_and_snaps_on_a_jump() {
        let mut s = Smoothed::new(walking(0.0, 90.0));
        s.advance(0.5);
        assert!((s.shown().0[0] - 2.0).abs() < 1e-3);
        // The update says it was 0.5 m behind the guess: no jump, an ease.
        s.update(walking(1.5, 90.0));
        assert!((s.shown().0[0] - 2.0).abs() < 1e-3);
        s.advance(EASE_S);
        assert!((s.shown().0[0] - (1.5 + 4.0 * EASE_S)).abs() < 1e-3);
        s.update(walking(500.0, 90.0));
        assert_eq!(s.shown().0[0], 500.0);
    }
}
