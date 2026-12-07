//! The world clock on the sky: world time (data/world.json `clock`, 72
//! real minutes a day) turned into the sky's hour and day, so the sun, the
//! moons and the light move. Engine-free; `main.rs` hands the hour to
//! Engine's physical sky every frame.

use solvane_rules::world::WorldFile;

/// Where the world clock stood when the game began, and how fast it runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyClock {
    /// World seconds at game time 0.
    pub start_s: f64,
    /// World seconds per second of game time (1: the real 72-minute day;
    /// 0: the sky stands still).
    pub speed: f64,
}

impl SkyClock {
    /// A clock that starts at `hour` (0..24) of world day 0.
    pub fn starting_at(world: &WorldFile, hour: f64, speed: f64) -> Self {
        Self {
            start_s: world.world_s_at(0, hour),
            speed,
        }
    }

    /// `SOLVANE_CLOCK`: `stop` holds the sky, a number runs it that many
    /// times as fast (60: a day in 72 seconds); unset, the real day.
    pub fn speed_from(setting: Option<&str>) -> f64 {
        match setting.map(str::trim) {
            Some("stop") | Some("off") | Some("0") => 0.0,
            Some(v) => v.parse::<f64>().ok().filter(|s| s.is_finite() && *s >= 0.0).unwrap_or(1.0),
            None => 1.0,
        }
    }

    /// World seconds at `game_s` seconds of game time.
    pub fn world_s(&self, game_s: f64) -> f64 {
        self.start_s + game_s * self.speed
    }

    /// The sky's hour (0..24) and whole days gone (for the moons' phases)
    /// at `game_s` seconds of game time.
    pub fn sky_at(&self, world: &WorldFile, game_s: f64) -> (f32, f32) {
        let s = self.world_s(game_s);
        let day = (s / world.clock.day_s).floor();
        (world.hour_of(s) as f32, day as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> WorldFile {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
        solvane_rules::Rules::load(dir).unwrap().world
    }

    #[test]
    fn the_sky_starts_at_the_hour_and_runs_a_72_minute_day() {
        let w = world();
        let c = SkyClock::starting_at(&w, 16.4, 1.0);
        let (h, d) = c.sky_at(&w, 0.0);
        assert!((h - 16.4).abs() < 1e-3 && d == 0.0);
        // A whole day later it is the same hour of the next day.
        let (h2, d2) = c.sky_at(&w, w.clock.day_s);
        assert!((h2 - 16.4).abs() < 1e-3 && d2 == 1.0);
        // Ten minutes after 16.4 the sun has set.
        assert!(c.sky_at(&w, 600.0).0 > 18.0);
        let held = SkyClock::starting_at(&w, 16.4, SkyClock::speed_from(Some("stop")));
        assert_eq!(held.sky_at(&w, 600.0), held.sky_at(&w, 0.0));
        assert_eq!(SkyClock::speed_from(Some("60")), 60.0);
        assert_eq!(SkyClock::speed_from(None), 1.0);
    }
}
