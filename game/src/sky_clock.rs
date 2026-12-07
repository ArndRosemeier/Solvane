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
                .ok_or_else(|| format!("SOLVANE_CLOCK={v:?}: use stop or a speed (1 = the real day)")),
        }
    }

    /// The sky's hour (0..24) and whole days gone (for the moons' phases)
    /// at `world_s` seconds of world time.
    pub fn sky_of(world: &WorldFile, world_s: f64) -> (f32, f32) {
        let day = (world_s / world.clock.day_s).floor().max(0.0);
        (world.hour_of(world_s) as f32, day as f32)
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
}
