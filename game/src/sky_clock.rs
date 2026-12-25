//! The world clock on the sky: world time (data/world.json `clock`, 72
//! real minutes a day; the save keeps it as `WorldSave::clock_s`) turned
//! into the sky's hour and day, so the sun, the moons and the light move.
//! Engine-free; `main.rs` hands the hour to Engine's physical sky every
//! frame.

use solvane_rules::world::WorldFile;

/// The sky at a world time.
pub struct SkyClock;

impl SkyClock {
    /// `SOLVANE_CLOCK`: `stop` holds the sky, a number runs it that many
    /// times as fast (60: a day in 72 seconds); unset, the real day. Any
    /// other value is an error, not a silent default.
    pub fn speed_from(setting: Option<&str>) -> Result<f64, String> {
        match setting.map(str::trim) {
            None => Ok(1.0),
            Some("stop") | Some("off") => Ok(0.0),
            Some(v) => v
                .parse::<f64>()
                .ok()
                .filter(|s| s.is_finite() && *s >= 0.0)
                .ok_or_else(|| {
                    format!("SOLVANE_CLOCK={v:?}: use stop or a speed (1 = the real day)")
                }),
        }
    }

    /// The sky's hour (0..24) and whole days gone (for the moons' phases)
    /// at `world_s` seconds of world time.
    pub fn sky_of(world: &WorldFile, world_s: f64) -> (f32, f32) {
        let hour = world.hour_of(world_s);
        // The world's day begins at dawn, the sky's at midnight: counted by the
        // world's, the moons would fall back a day in the middle of the night.
        let after_midnight = hour < world.clock.phases[0].hours[0] - 1e-6;
        let day =
            (world_s / world.clock.day_s).floor().max(0.0) + f64::from(u8::from(after_midnight));
        (hour as f32, day as f32)
    }

    /// The next time after `world_s` that the sky shows `hour` (today's if
    /// it is still to come, else tomorrow's): a night at an inn.
    pub fn next_hour(world: &WorldFile, world_s: f64, hour: f64) -> f64 {
        let day = (world_s / world.clock.day_s).floor().max(0.0) as u64;
        let today = world.world_s_at(day, hour);
        if today > world_s {
            today
        } else {
            world.world_s_at(day + 1, hour)
        }
    }

    /// The world time one sky hour after `world_s` (the F8 key: see dusk
    /// and night without waiting for them). Hours run at each phase's own
    /// pace, so this is not a fixed number of seconds.
    pub fn hour_later(world: &WorldFile, world_s: f64) -> f64 {
        let day_s = world.clock.day_s;
        let day = (world_s / day_s).floor().max(0.0) as u64;
        let hour = (world.hour_of(world_s) + 1.0).rem_euclid(24.0);
        let mut at = world.world_s_at(day, hour);
        while at <= world_s {
            at += day_s;
        }
        at
    }

    /// The time of day for the HUD: `Day 3, 21:40` (days counted from 1).
    pub fn label(world: &WorldFile, world_s: f64) -> String {
        let (hour, day) = Self::sky_of(world, world_s);
        let minutes = (hour as f64 * 60.0).floor() as u32 % (24 * 60);
        format!(
            "Day {}, {:02}:{:02}",
            day as u32 + 1,
            minutes / 60,
            minutes % 60
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> WorldFile {
        solvane_rules::test_rules().world.clone()
    }

    #[test]
    fn the_sky_runs_a_72_minute_day_from_the_hour_it_starts_at() {
        let w = world();
        let start = w.world_s_at(0, 16.4);
        let (h, d) = SkyClock::sky_of(&w, start);
        assert!((h - 16.4).abs() < 1e-3 && d == 0.0);
        // A whole day later it is the same hour of the next day.
        let (h2, d2) = SkyClock::sky_of(&w, start + w.clock.day_s);
        assert!((h2 - 16.4).abs() < 1e-3 && d2 == 1.0);
        // Ten minutes after 16.4 the sun has set.
        assert!(SkyClock::sky_of(&w, start + 600.0).0 > 18.0);
        // A new world's clock (0) is dawn.
        assert!((SkyClock::sky_of(&w, 0.0).0 - 5.4).abs() < 1e-3);
        assert_eq!(SkyClock::speed_from(Some("stop")), Ok(0.0));
        assert_eq!(SkyClock::speed_from(Some("60")), Ok(60.0));
        assert_eq!(SkyClock::speed_from(None), Ok(1.0));
        assert!(SkyClock::speed_from(Some("fast")).is_err());
    }

    #[test]
    fn the_sky_goes_on_evenly_past_midnight_and_dawn() {
        let w = world();
        let hours = |s: f64| {
            let (hour, day) = SkyClock::sky_of(&w, s);
            f64::from(day) * 24.0 + f64::from(hour)
        };
        let mut last = hours(w.clock.day_s);
        for s in 1..=1440 {
            let now = hours(w.clock.day_s + f64::from(s) * 6.0);
            assert!((0.0..0.2).contains(&(now - last)), "{last} and then {now}");
            last = now;
        }
    }

    #[test]
    fn f8_skips_one_sky_hour_through_every_phase_and_midnight() {
        let w = world();
        for start in [6.0, 12.5, 16.4, 17.9, 18.3, 23.5, 4.9, 5.0] {
            let t = w.world_s_at(2, start);
            let later = SkyClock::hour_later(&w, t);
            assert!(later > t, "{start}: time goes forward");
            let (h, _) = SkyClock::sky_of(&w, later);
            let want = (start + 1.0).rem_euclid(24.0);
            assert!(
                ((h as f64 - want + 12.0).rem_euclid(24.0) - 12.0).abs() < 1e-3,
                "{start} -> {h}"
            );
            assert!(
                later - t < w.clock.day_s / 6.0,
                "{start}: not a whole day skipped"
            );
        }
        assert_eq!(SkyClock::label(&w, w.world_s_at(2, 21.5)), "Day 3, 21:30");
    }
}

/// A moon of `data/looks/light.json` on Engine.
pub fn moon_spec(m: &crate::look::MoonLook) -> engine::prelude::MoonSpec {
    use engine::prelude::{rgb, MoonSpec};
    let [r, g, b] = m.color;
    let spec = MoonSpec::new(m.size, m.period_days, m.phase)
        .tilt(m.tilt_deg)
        .brightness(m.brightness)
        .color(rgb(r, g, b))
        .cracked(m.cracks)
        .shine(m.shine)
        .glowing(
            m.glow,
            rgb(m.glow_color[0], m.glow_color[1], m.glow_color[2]),
        )
        .shedding(m.shed);
    match m.debris {
        Some([density, width]) => spec.debris(density, width),
        None => spec,
    }
}
