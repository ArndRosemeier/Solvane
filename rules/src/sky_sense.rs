//! What fog, rain and snow do to eyes and ears (`ai.json` `weather`), the
//! same for a player and for an enemy.

use serde::Deserialize;

/// The weather over one spot, each from 0 to 1. The default is a fair day.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Weather {
    /// 1: a bank one sees a few dozen metres into.
    pub fog: f32,
    /// What falls, as rain or as snow.
    pub rain: f32,
    /// It falls as snow.
    pub snow: bool,
}

/// Where the fog of `weather.json` begins to count, and where it is a bank. What the player sees of
/// it is drawn by the same two numbers, so that nobody is hidden by a fog that is not there.
const FOG: [f32; 2] = [0.3, 0.8];

/// How thick the fog is (0..1) at this `fog` of `weather.json`.
pub fn thickness(fog: f32) -> f32 {
    ((fog - FOG[0]) / (FOG[1] - FOG[0])).clamp(0.0, 1.0)
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WeatherSense {
    /// Of the rain of `weather.json`: from here on it rains, from here on it storms.
    pub rain_from: f32,
    pub storm_from: f32,
    /// How far everybody sees in thick fog, in a downpour and in heavy snowfall, of what they see else.
    pub fog_sight: f32,
    pub rain_sight: f32,
    pub snow_sight: f32,
    /// How far a noise carries through a downpour, of what it carries else.
    pub rain_noise: f32,
    /// Rain from here on washes tracks away.
    pub washes_from: f32,
    pub note: String,
}

impl WeatherSense {
    /// How far one sees in it, of what one sees on a fair day. The worse of fog and rain counts.
    pub fn sight(&self, w: Weather) -> f32 {
        let falls = if w.snow { self.snow_sight } else { self.rain_sight };
        let through = |most: f32, share: f32| 1.0 + (most - 1.0) * share;
        through(self.fog_sight, w.fog).min(through(falls, self.downpour(w)))
    }
    /// How far a noise carries in it. Snow falls without a sound.
    pub fn noise(&self, w: Weather) -> f32 {
        if w.snow { 1.0 } else { 1.0 + (self.rain_noise - 1.0) * self.downpour(w) }
    }
    pub fn washes(&self, w: Weather) -> bool {
        !w.snow && w.rain >= self.washes_from
    }
    pub fn foggy(&self, w: Weather) -> bool {
        w.fog >= 0.5
    }
    pub fn rains(&self, w: Weather) -> bool {
        !w.snow && w.rain >= self.rain_from
    }
    pub fn storms(&self, w: Weather) -> bool {
        w.rain >= self.storm_from
    }
    pub fn snows(&self, w: Weather) -> bool {
        w.snow && w.rain >= self.rain_from
    }
    /// A drizzle dims nothing, a storm as much as rain can.
    fn downpour(&self, w: Weather) -> f32 {
        ((w.rain - self.rain_from) / (self.storm_from - self.rain_from)).clamp(0.0, 1.0)
    }

    pub(crate) fn faults(&self) -> Vec<String> {
        let mut why = vec![];
        let shares = [self.fog_sight, self.rain_sight, self.snow_sight, self.rain_noise];
        if shares.iter().any(|s| !(*s > 0.0 && *s <= 1.0)) {
            why.push("ai.json weather: sight and noise are shares above 0, at most 1".into());
        }
        if !(0.0 < self.rain_from && self.rain_from < self.storm_from) {
            why.push("ai.json weather: rain_from below storm_from".into());
        }
        why
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fog_and_a_downpour_shorten_sight_and_a_drizzle_does_not() {
        let s = &crate::test_rules().ai.weather;
        let fair = Weather::default();
        let fog = Weather { fog: 1.0, ..fair };
        let pours = Weather { rain: 0.9, ..fair };
        assert_eq!((s.sight(fair), s.noise(fair)), (1.0, 1.0));
        assert!((s.sight(fog) - s.fog_sight).abs() < 1e-6 && s.noise(fog) == 1.0);
        assert!((s.sight(pours) - s.rain_sight).abs() < 1e-6 && (s.noise(pours) - s.rain_noise).abs() < 1e-6);
        assert_eq!(s.sight(Weather { rain: s.rain_from, ..fair }), 1.0);
        let snow = Weather { snow: true, ..pours };
        assert!((s.sight(snow) - s.snow_sight).abs() < 1e-6 && s.noise(snow) == 1.0 && !s.rains(snow) && s.snows(snow));
        assert!(s.washes(pours) && !s.washes(snow) && !s.washes(fog));
        assert_eq!(s.sight(Weather { fog: 1.0, ..pours }), s.fog_sight.min(s.rain_sight), "the worse of both");
    }
}
