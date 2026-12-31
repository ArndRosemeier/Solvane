//! The body of a winged beast that sweeps over a spot (`host_sweeps.rs`): it leaves its perch,
//! climbs, comes down along its line behind its own shadow, crosses the spot low while it
//! breathes, and lands again. The host has it on its perch all the time. So when the sweep ends
//! early, because somebody attacks it there, the body hurries home from wherever it is.
use crate::host::sweeps::{Sweep, AWAY_S};
use engine::ease::smoothstep;
use engine::prelude::*;
use solvane_areas::dungeon::{SWOOP_LASTS_S, SWOOP_WARNS_S};
use solvane_base::flat;

/// How high it comes from, and how low it crosses the spot (m over the floor there).
const HIGH_M: f32 = 26.;
const LOW_M: f32 = 6.;
/// It begins its line this many times as far out as the line ends.
const FROM: f32 = 2.4;
/// Up from its perch, to the beginning of its line (s).
const CLIMBS_S: f32 = 1.7;
/// It is over the middle this long after the frost begins (s).
const OVER_S: f32 = 0.35;
/// How fast a body hurries home whose sweep was broken off (m/s).
const HURRIES_MPS: f32 = 45.;

/// Where on its line it is (1 is the end, 0 the middle), as its shadow shows it.
pub fn along(since_s: f32) -> f32 {
    let over = SWOOP_WARNS_S + OVER_S;
    FROM * (since_s - over) / (over - CLIMBS_S)
}

/// Where the body is `since_s` after its shadow came. `perch`: where it sits.
pub fn flight(s: &Sweep, perch: Vec3) -> Vec3 {
    let (over, lane) = (Vec3::from_array(s.over), Vec3::new(s.lane[0], 0., s.lane[1]));
    let on_line = |t: f32| {
        let k = along(t);
        let up = LOW_M + (HIGH_M - LOW_M) * (k / FROM).powi(2).min(1.);
        over + lane * k + Vec3::Y * up
    };
    // Off the line where the frost ends, and home in a wide bow.
    let leaves = SWOOP_WARNS_S + SWOOP_LASTS_S * 0.5;
    if s.since_s < CLIMBS_S {
        let t = smoothstep(0., CLIMBS_S, s.since_s);
        let mut p = perch.lerp(on_line(CLIMBS_S), t);
        p.y = perch.y + (over.y + HIGH_M - perch.y) * (t * std::f32::consts::FRAC_PI_2).sin();
        p
    } else if s.since_s < leaves {
        on_line(s.since_s)
    } else {
        let t = ((s.since_s - leaves) / (AWAY_S - leaves)).min(1.);
        // Two straight ways, bent into each other: on along the line, and down to the perch.
        let (from, on) = (on_line(leaves), on_line(leaves) + lane * 0.9 + Vec3::Y * 9.);
        let above = perch + Vec3::Y * 9.;
        let ease = 1. - (1. - t).powi(2);
        let (a, b, c) = (from.lerp(on, ease), on.lerp(above, ease), above.lerp(perch, ease));
        a.lerp(b, ease).lerp(b.lerp(c, ease), ease)
    }
}

/// How far one body is from its perch.
#[derive(Default)]
pub struct Sweeping {
    off: Option<(Vec3, f32)>,
}

impl Sweeping {
    pub fn aloft(&self) -> bool {
        self.off.is_some()
    }

    /// The place of the body whose feet the host has at `place`.
    pub fn pose(&mut self, sweep: Option<Sweep>, place: Place, dt: f32) -> Place {
        let perch = place.position;
        let before = self.off.map(|(off, _)| perch + off);
        let now = match (sweep, before) {
            (Some(s), _) => flight(&s, perch),
            (None, Some(at)) => at + (perch - at).clamp_length_max(HURRIES_MPS * dt),
            (None, None) => return place,
        };
        let off = now - perch;
        if off.length() < 0.05 {
            self.off = None;
            return place;
        }
        let way = now - before.unwrap_or(perch);
        let rests = self.off.map_or(place.yaw_degrees, |(_, yaw)| yaw);
        let yaw = if Vec2::new(way.x, way.z).length() > 0.02 { flat::yaw_of(way) } else { rests };
        // Before it lands it turns the way it sat.
        let near = 1. - smoothstep(0.5, 9., off.length());
        let sat = place.yaw_degrees;
        let landing = sweep.is_none_or(|s| s.since_s > SWOOP_WARNS_S);
        let turned = if landing { yaw + engine::angle::turn_deg(yaw, sat) * near } else { yaw };
        let slope = way.y.atan2(Vec2::new(way.x, way.z).length().max(1e-3)).to_degrees().clamp(-35., 25.);
        self.off = Some((off, yaw));
        Place { position: now, ..place }.with_yaw_deg(turned).with_pitch_deg(-slope * (1. - near))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_leaves_its_perch_crosses_the_spot_low_as_the_frost_begins_and_lands_without_a_jump() {
        let perch = Vec3::new(30., 5., -20.);
        let at = |since_s| flight(&Sweep { over: [0., 2., 0.], lane: [0., 18.], since_s }, perch);
        assert!(at(0.).distance(perch) < 0.01 && at(AWAY_S).distance(perch) < 0.01);
        let over = at(SWOOP_WARNS_S + OVER_S);
        assert!(over.x.hypot(over.z) < 0.01 && (over.y - 2. - LOW_M).abs() < 0.01, "{over}");
        let mut last = at(0.);
        for i in 1..=(AWAY_S * 60.) as usize {
            let p = at(i as f32 / 60.);
            assert!(p.distance(last) < 1.4, "it jumps {} m at {} s", p.distance(last), i as f32 / 60.);
            last = p;
        }
    }
}
