//! Deterministic regional weather, rare clear-night *Star-Ash* drift, and
//! high-altitude Pale Crown shooting stars (`data/world/veridia/weather.json`).
//!
//! Pure weather evaluation (`evaluate_weather`, `WeatherState`, `ShootingStarTrack`)
//! is Engine-free beyond math/sky types and unit-tested directly; [`WeatherSystem`]
//! drives Engine's [`SkyWeather`], wind, rain particle gating, Star-Ash emitters,
//! and tapered [`FxLine`] shooting-star streaks each frame without hitches.

use std::collections::BTreeMap;
use std::path::Path;

use engine::fx_lines::{FxLine, FxLineId};
use engine::particles::{
    ParticleBlend, ParticleMode, ParticleShape, ParticleSilhouette, SizeOverLife,
};
use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::continent::Continent;

use crate::look::Air;

/// Hard HDR ceiling for Star-Ash glints, shooting stars, and pocket anomaly boosts (05 §2.3).
pub const MAX_HDR_GLOW: f32 = 1.8;

/// Maximum simultaneous shooting stars active in the sky dome.
const MAX_ACTIVE_METEORS: usize = 3;

/// Number of tapered `FxLine` segments per shooting star (head -> fading tail).
const METEOR_SEGMENTS: usize = 4;

// ------------------------------------------------------------------ data schema

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeatherFile {
    #[serde(default)]
    pub note: String,
    pub default_climate: String,
    pub seed: u64,
    pub fade_fraction: f32,
    pub star_ash: StarAshConfig,
    pub shooting_stars: ShootingStarConfig,
    pub climates: BTreeMap<String, ClimateProfile>,
    pub regions: BTreeMap<String, RegionClimate>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StarAshConfig {
    /// Probability (~1 in 4–5 nights) that a given Solvanic night is a Star-Ash night.
    pub night_chance: f32,
    /// Minimum sky `night_weight` (0..1) required for Star-Ash drift.
    pub min_night_weight: f32,
    /// Maximum cloud cover (0..1) allowed for Star-Ash drift (clear nights only).
    pub max_cloud_cover: f32,
    /// Base spawn rate (particles/s) of primary silver-grey mineral ash motes.
    pub mote_rate: f32,
    /// Base spawn rate (particles/s) of sparse tumbling specular glints (~1–1.5% visual glint).
    pub glint_rate: f32,
    /// Primary mineral ash sRGB colour (`#DCE4F2`).
    pub mote_color: [u8; 3],
    /// Sparse specular glint sRGB colour (`#E8F0FF`).
    pub glint_color: [u8; 3],
    /// Emissive intensity of glints (strictly <= 1.8 HDR).
    pub glint_emissive: f32,
    /// Max fractional boost to Pale Crown / Concord pocket anomalies (1 + boost <= 1.8).
    pub anomaly_boost_max: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShootingStarConfig {
    /// Seconds between streaks on normal clear nights.
    pub normal_interval_s: [f32; 2],
    /// Seconds between streaks during Star-Ash nights.
    pub star_ash_interval_s: [f32; 2],
    /// Streak duration in seconds (`[0.45, 0.85]`).
    pub duration_s: [f32; 2],
    /// Elevation angle above horizon in degrees (`[22, 72]`, strictly high sky dome).
    pub elevation_deg: [f32; 2],
    /// Sky dome distance from eye in metres (`[360, 480]`).
    pub radius_m: [f32; 2],
    /// Suppressed whenever `daylight > max_daylight`.
    pub max_daylight: f32,
    /// Suppressed whenever `cloud_cover > max_cloud_cover`.
    pub max_cloud_cover: f32,
    /// Suppressed whenever `rain > max_rain`.
    pub max_rain: f32,
    /// Peak head glow (strictly <= 1.8 HDR).
    pub glow: f32,
    /// Pale silver-ivory head tint (`#DCE4F2`).
    pub color: [u8; 3],
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClimateProfile {
    #[serde(default)]
    pub note: String,
    /// World hours per weather slot (1 world hour = 3 real minutes at default clock).
    pub slot_hours: f32,
    /// Extra valley mist boost around dawn (`05:00..08:30`).
    pub morning_mist: f32,
    pub sequence: Vec<WeatherStep>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherKind {
    Clear,
    Overcast,
    Mist,
    Rain,
    Squall,
}

impl WeatherKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Clear => "clear",
            Self::Overcast => "overcast",
            Self::Mist => "mist",
            Self::Rain => "rain",
            Self::Squall => "squall",
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeatherStep {
    pub kind: WeatherKind,
    pub cover: f32,
    pub density: f32,
    pub dark: f32,
    pub sun: f32,
    pub fog: f32,
    pub rain: f32,
    pub wind: f32,
    pub haze_mult: f32,
    pub distance_scale_mult: f32,
    pub haze_height_mult: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionClimate {
    pub climate: String,
    #[serde(default)]
    pub phase_offset_hours: f32,
    #[serde(default = "one")]
    pub rain_bias: f32,
    #[serde(default = "one")]
    pub mist_bias: f32,
    #[serde(default = "one")]
    pub wind_bias: f32,
}

fn one() -> f32 {
    1.0
}

impl WeatherFile {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let file: Self =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        file.validate()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(file)
    }

    pub fn validate(&self) -> Result<(), String> {
        if !self.climates.contains_key(&self.default_climate) {
            return Err(format!(
                "default_climate {:?} not found in climates",
                self.default_climate
            ));
        }
        if !(0.05..=0.5).contains(&self.fade_fraction) {
            return Err(format!(
                "fade_fraction {} must be within 0.05..=0.5",
                self.fade_fraction
            ));
        }
        if self.star_ash.glint_emissive > MAX_HDR_GLOW || self.star_ash.glint_emissive < 0.0 {
            return Err(format!(
                "star_ash.glint_emissive {} exceeds HDR budget 0..={MAX_HDR_GLOW}",
                self.star_ash.glint_emissive
            ));
        }
        if 1.0 + self.star_ash.anomaly_boost_max > MAX_HDR_GLOW
            || self.star_ash.anomaly_boost_max < 0.0
        {
            return Err(format!(
                "star_ash.anomaly_boost_max {} pushes anomaly boost above {MAX_HDR_GLOW}x HDR",
                self.star_ash.anomaly_boost_max
            ));
        }
        if self.shooting_stars.glow > MAX_HDR_GLOW || self.shooting_stars.glow < 0.0 {
            return Err(format!(
                "shooting_stars.glow {} exceeds HDR budget 0..={MAX_HDR_GLOW}",
                self.shooting_stars.glow
            ));
        }
        if self.shooting_stars.elevation_deg[0] < 18.0
            || self.shooting_stars.elevation_deg[1] > 85.0
            || self.shooting_stars.elevation_deg[0] >= self.shooting_stars.elevation_deg[1]
        {
            return Err(format!(
                "shooting_stars.elevation_deg {:?} must stay high in sky dome",
                self.shooting_stars.elevation_deg
            ));
        }
        if self.shooting_stars.radius_m[0] < 300.0
            || self.shooting_stars.radius_m[0] >= self.shooting_stars.radius_m[1]
        {
            return Err(format!(
                "shooting_stars.radius_m {:?} must be high sky dome (>= 300 m)",
                self.shooting_stars.radius_m
            ));
        }
        for (id, c) in &self.climates {
            if c.sequence.is_empty() {
                return Err(format!("climate {id:?} has empty sequence"));
            }
            if !(c.slot_hours.is_finite() && c.slot_hours > 0.1) {
                return Err(format!(
                    "climate {id:?} invalid slot_hours {}",
                    c.slot_hours
                ));
            }
        }
        for (region, rc) in &self.regions {
            if !self.climates.contains_key(&rc.climate) {
                return Err(format!(
                    "region {region:?} references unknown climate {:?}",
                    rc.climate
                ));
            }
        }
        Ok(())
    }
}

// ------------------------------------------------------------------ overrides

/// Explicit `SOLVANE_WEATHER` override for deterministic testing and calibration shots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherOverride {
    Clear,
    Overcast,
    Rain,
    Squall,
    StarAsh,
}

impl WeatherOverride {
    /// Parse `SOLVANE_WEATHER=clear|overcast|rain|squall|star_ash`.
    /// Empty or unset returns `Ok(None)`; any unknown token returns `Err`.
    pub fn from_setting(setting: Option<&str>) -> Result<Option<Self>, String> {
        let Some(raw) = setting.map(str::trim).filter(|s| !s.is_empty()) else {
            return Ok(None);
        };
        match raw.to_ascii_lowercase().as_str() {
            "clear" => Ok(Some(Self::Clear)),
            "overcast" => Ok(Some(Self::Overcast)),
            "rain" => Ok(Some(Self::Rain)),
            "squall" => Ok(Some(Self::Squall)),
            "star_ash" => Ok(Some(Self::StarAsh)),
            _ => Err(format!(
                "SOLVANE_WEATHER={raw:?}: use clear, overcast, rain, squall, or star_ash"
            )),
        }
    }

    pub fn from_env() -> Result<Option<Self>, String> {
        let val = std::env::var("SOLVANE_WEATHER").ok();
        Self::from_setting(val.as_deref())
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Clear => "clear",
            Self::Overcast => "overcast",
            Self::Rain => "rain",
            Self::Squall => "squall",
            Self::StarAsh => "star_ash",
        }
    }
}

// ------------------------------------------------------- pure weather evaluation

/// Evaluated weather state at one world time and camera location.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherState {
    pub kind: WeatherKind,
    pub sky: SkyWeather,
    pub wind: f32,
    pub haze_mult: f32,
    pub distance_scale_mult: f32,
    pub haze_height_mult: f32,
    pub night_weight: f32,
    pub daylight: f32,
    pub night_id: i64,
    pub star_ash_intensity: f32,
    pub sheltered: bool,
}

impl Default for WeatherState {
    fn default() -> Self {
        Self {
            kind: WeatherKind::Clear,
            sky: SkyWeather::CLEAR,
            wind: 0.55,
            haze_mult: 1.0,
            distance_scale_mult: 1.0,
            haze_height_mult: 1.0,
            night_weight: 0.0,
            daylight: 1.0,
            night_id: 0,
            star_ash_intensity: 0.0,
            sheltered: false,
        }
    }
}

impl WeatherState {
    /// Convert to the `SkyWeather` handed to Engine, respecting whether the
    /// physical atmosphere is active (`has_atmosphere`) so fog isn't doubled.
    pub fn sky_weather(&self, has_atmosphere: bool, fallback_air: f32) -> SkyWeather {
        let mut w = self.sky;
        if self.sheltered {
            w.rain = 0.0;
        }
        w.fog = if has_atmosphere {
            (w.fog * 0.45).clamp(0.0, 0.35)
        } else {
            w.fog.max(fallback_air).clamp(0.0, 1.0)
        };
        w
    }

    /// Subtly modulate regional/pocket [`Air`] haze & mist distance during
    /// rain, squalls, and valley morning mist.
    pub fn modulate_air(&self, base: &Air) -> Air {
        if self.sheltered {
            return base.clone();
        }
        Air {
            haze: (base.haze * self.haze_mult).clamp(0.5, 44.0),
            haze_height_m: base
                .haze_height_m
                .map(|h| (h * self.haze_height_mult).clamp(240.0, 5000.0)),
            distance_scale: (base.distance_scale * self.distance_scale_mult).clamp(0.5, 28.0),
            ground: base.ground,
        }
    }

    /// Human-readable label for `world.report("weather", ...)`.
    pub fn report_label(&self) -> &'static str {
        if self.star_ash_intensity > 0.25 {
            "star_ash"
        } else {
            self.kind.as_str()
        }
    }
}

/// Evaluate deterministic regional weather for a continent at `(eye_x, eye_z)`.
pub fn evaluate_at(
    file: &WeatherFile,
    world_time_hours: f32,
    continent: &Continent,
    eye_x: f32,
    eye_z: f32,
    override_kind: Option<WeatherOverride>,
    sheltered: bool,
) -> WeatherState {
    let regions = continent
        .regions_at(eye_x, eye_z)
        .map(|(idx, w)| (continent.map.regions[idx].biome.as_str(), w));
    evaluate_weather(file, world_time_hours, regions, override_kind, sheltered)
}

/// Pure deterministic regional weather evaluation from `(world_time_hours, region weights)`.
pub fn evaluate_weather<'a>(
    file: &WeatherFile,
    world_time_hours: f32,
    regions: impl IntoIterator<Item = (&'a str, f32)>,
    override_kind: Option<WeatherOverride>,
    sheltered: bool,
) -> WeatherState {
    let t_hours = if world_time_hours.is_finite() {
        world_time_hours.max(0.0)
    } else {
        15.5
    };
    let hour = t_hours.rem_euclid(24.0);
    let (night_weight, daylight) = sky_day_night(hour);
    // Dusk-to-dawn continuous night index so Star-Ash never flips at midnight.
    let night_id = ((t_hours + 6.0) / 24.0).floor() as i64;

    let sample = if let Some(ov) = override_kind {
        override_sample(ov)
    } else {
        let mut w_sum = 0.0f32;
        let mut acc = Sample::ZERO;
        let mut best_kind = WeatherKind::Clear;
        let mut best_w = -1.0f32;
        for (biome, weight) in regions {
            if weight <= 0.0 || !weight.is_finite() {
                continue;
            }
            let s = evaluate_region_sample(file, biome, t_hours, hour);
            acc.add_scaled(&s, weight);
            w_sum += weight;
            if weight > best_w {
                best_w = weight;
                best_kind = s.kind;
            }
        }
        if w_sum > 0.0 {
            acc.scale(1.0 / w_sum);
            acc.kind = classify_kind(&acc, best_kind);
            acc
        } else {
            evaluate_region_sample(file, "", t_hours, hour)
        }
    };

    let rain = if sheltered {
        0.0
    } else {
        sample.rain.clamp(0.0, 1.0)
    };
    let sky = SkyWeather {
        cover: sample.cover.clamp(0.0, 1.0),
        density: sample.density.clamp(0.0, 1.0),
        dark: sample.dark.clamp(0.0, 1.0),
        sun: sample.sun.clamp(0.0, 1.0),
        fog: sample.fog.clamp(0.0, 1.0),
        rain,
    };

    let star_ash_intensity = compute_star_ash_intensity(
        &file.star_ash,
        file.seed,
        night_id,
        night_weight,
        sky.cover,
        override_kind == Some(WeatherOverride::StarAsh),
        sheltered,
    );

    WeatherState {
        kind: sample.kind,
        sky,
        wind: sample.wind.clamp(0.0, 3.5),
        haze_mult: sample.haze_mult.clamp(0.75, 2.2),
        distance_scale_mult: sample.distance_scale_mult.clamp(0.85, 1.6),
        haze_height_mult: sample.haze_height_mult.clamp(0.55, 1.2),
        night_weight,
        daylight,
        night_id,
        star_ash_intensity,
        sheltered,
    }
}

#[derive(Debug, Clone, Copy)]
struct Sample {
    kind: WeatherKind,
    cover: f32,
    density: f32,
    dark: f32,
    sun: f32,
    fog: f32,
    rain: f32,
    wind: f32,
    haze_mult: f32,
    distance_scale_mult: f32,
    haze_height_mult: f32,
}

impl Sample {
    const ZERO: Self = Self {
        kind: WeatherKind::Clear,
        cover: 0.0,
        density: 0.0,
        dark: 0.0,
        sun: 0.0,
        fog: 0.0,
        rain: 0.0,
        wind: 0.0,
        haze_mult: 0.0,
        distance_scale_mult: 0.0,
        haze_height_mult: 0.0,
    };

    fn from_step(s: WeatherStep) -> Self {
        Self {
            kind: s.kind,
            cover: s.cover,
            density: s.density,
            dark: s.dark,
            sun: s.sun,
            fog: s.fog,
            rain: s.rain,
            wind: s.wind,
            haze_mult: s.haze_mult,
            distance_scale_mult: s.distance_scale_mult,
            haze_height_mult: s.haze_height_mult,
        }
    }

    fn lerp(a: &Self, b: &Self, t: f32) -> Self {
        let l = |x: f32, y: f32| x + (y - x) * t;
        Self {
            kind: if t < 0.5 { a.kind } else { b.kind },
            cover: l(a.cover, b.cover),
            density: l(a.density, b.density),
            dark: l(a.dark, b.dark),
            sun: l(a.sun, b.sun),
            fog: l(a.fog, b.fog),
            rain: l(a.rain, b.rain),
            wind: l(a.wind, b.wind),
            haze_mult: l(a.haze_mult, b.haze_mult),
            distance_scale_mult: l(a.distance_scale_mult, b.distance_scale_mult),
            haze_height_mult: l(a.haze_height_mult, b.haze_height_mult),
        }
    }

    fn add_scaled(&mut self, other: &Self, w: f32) {
        self.cover += other.cover * w;
        self.density += other.density * w;
        self.dark += other.dark * w;
        self.sun += other.sun * w;
        self.fog += other.fog * w;
        self.rain += other.rain * w;
        self.wind += other.wind * w;
        self.haze_mult += other.haze_mult * w;
        self.distance_scale_mult += other.distance_scale_mult * w;
        self.haze_height_mult += other.haze_height_mult * w;
    }

    fn scale(&mut self, k: f32) {
        self.cover *= k;
        self.density *= k;
        self.dark *= k;
        self.sun *= k;
        self.fog *= k;
        self.rain *= k;
        self.wind *= k;
        self.haze_mult *= k;
        self.distance_scale_mult *= k;
        self.haze_height_mult *= k;
    }
}

fn override_sample(ov: WeatherOverride) -> Sample {
    match ov {
        WeatherOverride::Clear => Sample {
            kind: WeatherKind::Clear,
            cover: 0.28,
            density: 0.40,
            dark: 0.0,
            sun: 1.0,
            fog: 0.0,
            rain: 0.0,
            wind: 0.55,
            haze_mult: 1.0,
            distance_scale_mult: 1.0,
            haze_height_mult: 1.0,
        },
        WeatherOverride::Overcast => Sample {
            kind: WeatherKind::Overcast,
            cover: 0.90,
            density: 0.78,
            dark: 0.28,
            sun: 0.28,
            fog: 0.10,
            rain: 0.0,
            wind: 0.90,
            haze_mult: 1.30,
            distance_scale_mult: 1.10,
            haze_height_mult: 0.90,
        },
        WeatherOverride::Rain => Sample {
            kind: WeatherKind::Rain,
            cover: 0.92,
            density: 0.84,
            dark: 0.42,
            sun: 0.16,
            fog: 0.18,
            rain: 0.58,
            wind: 1.18,
            haze_mult: 1.52,
            distance_scale_mult: 1.18,
            haze_height_mult: 0.82,
        },
        WeatherOverride::Squall => Sample {
            kind: WeatherKind::Squall,
            cover: 0.98,
            density: 0.94,
            dark: 0.62,
            sun: 0.10,
            fog: 0.28,
            rain: 0.92,
            wind: 1.85,
            haze_mult: 1.68,
            distance_scale_mult: 1.24,
            haze_height_mult: 0.80,
        },
        WeatherOverride::StarAsh => Sample {
            kind: WeatherKind::Clear,
            cover: 0.16,
            density: 0.28,
            dark: 0.0,
            sun: 1.0,
            fog: 0.02,
            rain: 0.0,
            wind: 0.42,
            haze_mult: 0.96,
            distance_scale_mult: 0.98,
            haze_height_mult: 1.02,
        },
    }
}

fn classify_kind(s: &Sample, fallback: WeatherKind) -> WeatherKind {
    if s.rain >= 0.70 {
        WeatherKind::Squall
    } else if s.rain >= 0.15 {
        WeatherKind::Rain
    } else if s.cover >= 0.72 {
        WeatherKind::Overcast
    } else if s.fog >= 0.10 || s.haze_mult >= 1.32 {
        WeatherKind::Mist
    } else {
        fallback
    }
}

fn evaluate_region_sample(file: &WeatherFile, biome: &str, t_hours: f32, hour: f32) -> Sample {
    let rc = file.regions.get(biome);
    let climate_id = rc
        .map(|r| r.climate.as_str())
        .unwrap_or(file.default_climate.as_str());
    let profile = file
        .climates
        .get(climate_id)
        .or_else(|| file.climates.get(&file.default_climate))
        .expect("validated WeatherFile has default_climate");

    let offset = rc.map_or(0.0, |r| r.phase_offset_hours);
    let rain_bias = rc.map_or(1.0, |r| r.rain_bias);
    let mist_bias = rc.map_or(1.0, |r| r.mist_bias);
    let wind_bias = rc.map_or(1.0, |r| r.wind_bias);

    let slot_f = (t_hours + offset).max(0.0) / profile.slot_hours;
    let slot = slot_f.floor() as u64;
    let frac = slot_f - slot as f32;

    let cur = slot_sample(profile, slot, file.seed);
    let next = slot_sample(profile, slot + 1, file.seed);

    // Hold steady in the middle of each slot, then smoothstep C1 crossfade across the final
    // `fade_fraction` (at default 3.0 world h & 0.35 fade -> ~3.15 real minutes crossfade).
    let hold = 1.0 - file.fade_fraction;
    let blend = if frac <= hold {
        0.0
    } else {
        smoothstep(0.0, 1.0, (frac - hold) / file.fade_fraction)
    };
    let mut s = Sample::lerp(&cur, &next, blend);

    // Apply subtle region biases.
    s.rain = (s.rain * rain_bias).clamp(0.0, 1.0);
    s.wind = (s.wind * wind_bias).clamp(0.0, 3.5);
    let mist_extra = (mist_bias - 1.0).max(-0.35);
    s.fog = (s.fog * mist_bias).clamp(0.0, 0.5);
    s.haze_mult = (s.haze_mult + (s.haze_mult - 1.0) * mist_extra).clamp(0.85, 2.0);

    // Dawn / early-morning valley mist bell curve peaking around 06:15 (04:45..08:45).
    let dawn_bell = bell(hour, 6.25, 1.65);
    if dawn_bell > 0.001 && profile.morning_mist > 0.0 {
        let m = dawn_bell * profile.morning_mist * mist_bias * (1.0 - s.rain * 0.5);
        s.fog = (s.fog + m * 0.32).clamp(0.0, 0.45);
        s.haze_mult = (s.haze_mult + m * 0.65).clamp(0.85, 2.1);
        s.distance_scale_mult = (s.distance_scale_mult + m * 0.25).clamp(0.9, 1.5);
        s.haze_height_mult = (s.haze_height_mult * (1.0 - m * 0.38)).clamp(0.55, 1.15);
    }

    s.kind = classify_kind(&s, s.kind);
    s
}

/// Evaluate one deterministic slot from a climate's sequence with subtle per-cycle
/// variation so multi-day journeys feel organic while remaining 100% deterministic.
fn slot_sample(profile: &ClimateProfile, slot: u64, seed: u64) -> Sample {
    let len = profile.sequence.len() as u64;
    let cycle = slot / len;
    let idx = (slot % len) as usize;
    let mut s = Sample::from_step(profile.sequence[idx]);
    if cycle > 0 {
        // Gentle ±8% deterministic modulation on later cycles (keeps Day 0 untouched).
        let h = hash_unit(seed ^ cycle.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ slot);
        let jitter = (h * 2.0 - 1.0) * 0.08;
        s.cover = (s.cover + jitter * 0.6).clamp(0.08, 1.0);
        s.wind = (s.wind * (1.0 + jitter)).clamp(0.15, 3.0);
        if s.rain > 0.0 {
            s.rain = (s.rain * (1.0 + jitter)).clamp(0.08, 1.0);
        }
    }
    s
}

/// Exact sun day/night weights matching Engine's [`PhysicalSky`].
pub fn sky_day_night(hour: f32) -> (f32, f32) {
    let sky = PhysicalSky::at_hour(hour.rem_euclid(24.0));
    let sun_up = sky.sun().y;
    let night = 1.0 - smoothstep(-0.2, 0.02, sun_up);
    let daylight = smoothstep(-0.12, 0.15, sun_up);
    (night, daylight)
}

/// Deterministic Star-Ash night roll: ~1 in 4–5 Solvanic nights (`night_chance`).
pub fn is_star_ash_night(seed: u64, night_id: i64, night_chance: f32) -> bool {
    let key = seed ^ (night_id as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ 0x57A8_A540_0000_0001;
    hash_unit(key) < night_chance.clamp(0.0, 1.0)
}

/// Smooth Star-Ash intensity ∈ [0.0, 1.0], strictly gated to clear nights outdoors.
pub fn compute_star_ash_intensity(
    cfg: &StarAshConfig,
    seed: u64,
    night_id: i64,
    night_weight: f32,
    cloud_cover: f32,
    forced: bool,
    sheltered: bool,
) -> f32 {
    if sheltered || night_weight <= cfg.min_night_weight || cloud_cover >= cfg.max_cloud_cover {
        return 0.0;
    }
    if !forced && !is_star_ash_night(seed, night_id, cfg.night_chance) {
        return 0.0;
    }
    let night_ramp = smoothstep(
        cfg.min_night_weight,
        (cfg.min_night_weight + 0.18).min(0.98),
        night_weight,
    );
    let clear_ramp = 1.0
        - smoothstep(
            (cfg.max_cloud_cover - 0.14).max(0.0),
            cfg.max_cloud_cover,
            cloud_cover,
        );
    (night_ramp * clear_ramp).clamp(0.0, 1.0)
}

// --------------------------------------------------- shooting stars (pure math)

/// Whether Pale Crown shooting stars may appear in the current weather state.
pub fn shooting_stars_allowed(cfg: &ShootingStarConfig, state: &WeatherState) -> bool {
    !state.sheltered
        && state.daylight <= cfg.max_daylight
        && state.sky.cover <= cfg.max_cloud_cover
        && state.sky.rain <= cfg.max_rain
}

/// Pure sky-dome arc for one high-altitude Pale Crown debris streak.
#[derive(Debug, Clone, Copy)]
pub struct ShootingStarTrack {
    /// Unit direction on the upper sky dome at `u = 0`.
    pub start_dir: Vec3,
    /// Unit direction on the upper sky dome at `u = 1`.
    pub end_dir: Vec3,
    /// Radius of the sky dome from `eye` in metres (`360..480 m`).
    pub radius_m: f32,
    /// Total glide duration in seconds (`0.45..0.85 s`).
    pub duration_s: f32,
    /// Peak head glow (`<= 1.8`).
    pub glow: f32,
    /// Base pale silver-ivory tint (`#DCE4F2`).
    pub color: [u8; 3],
}

impl ShootingStarTrack {
    /// Spawn a deterministic high-altitude shooting star loosely angled outward
    /// from the Pale Crown's sky direction / orbital debris arc.
    ///
    /// When `aim_hint` is `Some(forward)` (used for forced `SOLVANE_WEATHER=star_ash`
    /// calibration frames), places the streak in the upper sky ahead of the camera
    /// while still angling along the Pale Crown debris vector and obeying strict
    /// elevation & sky-dome radius bounds.
    pub fn spawn(
        rng: &mut u64,
        cfg: &ShootingStarConfig,
        crown_dir: Option<Vec3>,
        aim_hint: Option<Vec3>,
    ) -> Self {
        let el_min = cfg.elevation_deg[0].to_radians();
        let el_max = cfg.elevation_deg[1].to_radians();
        let radius_m = lerp(cfg.radius_m[0], cfg.radius_m[1], next_unit(rng));
        let duration_s = if aim_hint.is_some() {
            lerp(cfg.duration_s[0], cfg.duration_s[1], 0.68)
        } else {
            lerp(cfg.duration_s[0], cfg.duration_s[1], next_unit(rng))
        };

        // Pick starting azimuth & elevation strictly in the high sky dome.
        let (az, el) = if let Some(fwd) = aim_hint {
            let base_az = fwd.x.atan2(fwd.z);
            // Slightly offset left/right of center so it crosses the upper third naturally.
            let az_off = lerp(-0.32, 0.32, next_unit(rng));
            let el_lo = (el_min + 0.08).min(el_max - 0.12);
            let el_hi = (el_min + 0.34).min(el_max - 0.06);
            (base_az + az_off, lerp(el_lo, el_hi, next_unit(rng)))
        } else {
            let base_az = crown_dir.map_or(0.0, |d| d.x.atan2(d.z));
            // Cluster somewhat around the Pale Crown's hemisphere, but spread across sky.
            let spread = lerp(-std::f32::consts::PI, std::f32::consts::PI, next_unit(rng));
            let az = base_az + spread * 0.85;
            let el = lerp(el_min + 0.14, el_max - 0.04, next_unit(rng));
            (az, el)
        };

        let start_dir = dir_from_az_el(az, el);

        // Travel direction: tangent on the sky dome, angled outward from the Pale Crown
        // (or along a diagonal celestial arc if the Crown is near the start point).
        let radiant = crown_dir
            .filter(|d| d.length_squared() > 0.25)
            .map(Vec3::normalize)
            .unwrap_or_else(|| Vec3::new(-0.35, 0.72, 0.60).normalize());
        let outward = start_dir - radiant * start_dir.dot(radiant);
        let base_tan = if outward.length_squared() > 0.04 {
            outward.normalize()
        } else {
            // Perpendicular orbital tangent when near the radiant.
            start_dir.cross(Vec3::Y).normalize_or(Vec3::X)
        };
        // Slight organic angular variation & gentle downward glide component.
        let side = start_dir.cross(base_tan).normalize_or(Vec3::X);
        let twist = lerp(-0.35, 0.35, next_unit(rng));
        let mut tangent = (base_tan * twist.cos() + side * twist.sin()).normalize_or(base_tan);
        // Prefer gentle horizontal/downward sky glide rather than shooting straight up.
        if tangent.y > 0.18 {
            tangent = (tangent - Vec3::Y * (tangent.y + 0.12)).normalize_or(tangent);
        }
        // Re-project tangent perpendicular to start_dir.
        tangent = (tangent - start_dir * tangent.dot(start_dir)).normalize_or(base_tan);

        // Angular arc length: 10°..16° across the sky dome.
        let arc_rad = lerp(10.0f32.to_radians(), 16.0f32.to_radians(), next_unit(rng));
        let raw_end = (start_dir * arc_rad.cos() + tangent * arc_rad.sin()).normalize();
        // Clamp end elevation strictly inside [el_min, el_max] so the streak NEVER approaches the ground.
        let end_dir = clamp_elevation(raw_end, el_min, el_max);

        Self {
            start_dir: clamp_elevation(start_dir, el_min, el_max),
            end_dir,
            radius_m,
            duration_s,
            glow: cfg.glow.clamp(0.2, MAX_HDR_GLOW),
            color: cfg.color,
        }
    }

    /// World position along the high-altitude sky dome arc for `u ∈ [0, 1]`.
    pub fn point_at(&self, eye: Vec3, u: f32) -> Vec3 {
        let dir = self.dir_at(u);
        eye + dir * self.radius_m
    }

    /// Unit sky direction along the arc for `u ∈ [0, 1]`.
    pub fn dir_at(&self, u: f32) -> Vec3 {
        let t = u.clamp(0.0, 1.0);
        self.start_dir
            .lerp(self.end_dir, t)
            .normalize_or(self.start_dir)
    }

    /// Tapered 4-segment streak geometry `(a, b, width_m, glow, opacity, color)` at `age` seconds.
    pub fn segments(
        &self,
        eye: Vec3,
        age: f32,
    ) -> Option<[(Vec3, Vec3, f32, f32, f32, Color); METEOR_SEGMENTS]> {
        if age < 0.0 || age >= self.duration_s {
            return None;
        }
        let t = (age / self.duration_s).clamp(0.0, 1.0);
        // Smooth fade-in and fade-out envelope.
        let env = smoothstep(0.0, 0.14, t) * (1.0 - smoothstep(0.62, 1.0, t));
        if env <= 0.005 {
            return None;
        }
        // Head glides 0 -> 1; tail trails behind smoothly.
        let head_u = t;
        let tail_len = 0.42 * smoothstep(0.0, 0.22, t) * (1.0 - 0.35 * smoothstep(0.75, 1.0, t));
        let tail_u = (head_u - tail_len).max(0.0);
        if head_u - tail_u < 1e-4 {
            return None;
        }

        let [r, g, b] = self.color;
        let head_col = Color::rgb(
            r.saturating_add(14),
            g.saturating_add(12),
            b.saturating_add(10),
        );
        let mid1_col = Color::rgb(r, g, b);
        let mid2_col = Color::rgb(
            (r as f32 * 0.90) as u8,
            (g as f32 * 0.92) as u8,
            (b as f32 * 0.95) as u8,
        );
        let tail_col = Color::rgb(
            (r as f32 * 0.78) as u8,
            (g as f32 * 0.82) as u8,
            (b as f32 * 0.88) as u8,
        );

        // 4 contiguous segments from bright tapered head to whisper-thin tail.
        let splits: [(f32, f32, f32, f32, f32, Color); METEOR_SEGMENTS] = [
            (0.00, 0.22, 1.55, self.glow, 0.96, head_col),
            (
                0.22,
                0.48,
                1.10,
                (self.glow * 0.86).min(MAX_HDR_GLOW),
                0.66,
                mid1_col,
            ),
            (
                0.48,
                0.74,
                0.68,
                (self.glow * 0.70).min(MAX_HDR_GLOW),
                0.34,
                mid2_col,
            ),
            (
                0.74,
                1.00,
                0.35,
                (self.glow * 0.52).min(MAX_HDR_GLOW),
                0.14,
                tail_col,
            ),
        ];

        let mut out = [(Vec3::ZERO, Vec3::ZERO, 1.0, 1.0, 0.0, Color::WHITE); METEOR_SEGMENTS];
        for (i, &(f0, f1, width, glow, op, col)) in splits.iter().enumerate() {
            let u0 = lerp(head_u, tail_u, f0);
            let u1 = lerp(head_u, tail_u, f1);
            out[i] = (
                self.point_at(eye, u0),
                self.point_at(eye, u1),
                width,
                glow,
                (op * env).clamp(0.0, 1.0),
                col,
            );
        }
        Some(out)
    }
}

// ------------------------------------------------------------ runtime system

struct ActiveMeteor {
    track: ShootingStarTrack,
    age: f32,
    lines: [FxLineId; METEOR_SEGMENTS],
}

/// Output of one per-frame [`WeatherSystem::update`] tick.
#[derive(Debug, Clone)]
pub struct WeatherTick {
    pub state: WeatherState,
    /// One-time subtle atmospheric message when a Star-Ash night begins.
    pub notice: Option<&'static str>,
    pub active_meteors: usize,
}

/// Lightweight per-frame weather, Star-Ash, and shooting-star runtime controller.
pub struct WeatherSystem {
    file: WeatherFile,
    override_kind: Option<WeatherOverride>,
    star_ash_motes: Option<EmitterId>,
    star_ash_glints: Option<EmitterId>,
    star_ash_level: f32,
    noticed_star_ash_night: Option<i64>,
    meteors: Vec<ActiveMeteor>,
    next_meteor_s: f32,
    rng: u64,
    forced_star_spawned: bool,
    last_state: WeatherState,
}

impl WeatherSystem {
    pub fn new(file: WeatherFile, override_kind: Option<WeatherOverride>) -> Self {
        let mut rng = file.seed ^ 0xA24B_AED4_963E_E407;
        let first_wait = if override_kind == Some(WeatherOverride::StarAsh) {
            0.05
        } else {
            lerp(
                file.shooting_stars.normal_interval_s[0],
                file.shooting_stars.normal_interval_s[1],
                next_unit(&mut rng),
            ) * 0.5
        };
        Self {
            file,
            override_kind,
            star_ash_motes: None,
            star_ash_glints: None,
            star_ash_level: 0.0,
            noticed_star_ash_night: None,
            meteors: Vec::with_capacity(MAX_ACTIVE_METEORS),
            next_meteor_s: first_wait,
            rng,
            forced_star_spawned: false,
            last_state: WeatherState::default(),
        }
    }

    pub fn file(&self) -> &WeatherFile {
        &self.file
    }

    pub fn override_kind(&self) -> Option<WeatherOverride> {
        self.override_kind
    }

    /// Forces a weather (the cheat menu), or `None` for the regions' own.
    pub fn set_override(&mut self, kind: Option<WeatherOverride>) {
        self.override_kind = kind;
    }

    pub fn last_state(&self) -> WeatherState {
        self.last_state
    }

    /// Evaluate the weather state purely at `(world_time_hours, eye_x, eye_z)`
    /// without mutating runtime emitters (useful for `frame.first` sky setup so
    /// Engine opens immediately wet when starting in rain/squall).
    pub fn sample(
        &self,
        continent: &Continent,
        world_time_hours: f32,
        eye_x: f32,
        eye_z: f32,
        sheltered: bool,
    ) -> WeatherState {
        evaluate_at(
            &self.file,
            world_time_hours,
            continent,
            eye_x,
            eye_z,
            self.override_kind,
            sheltered,
        )
    }

    /// Per-frame lightweight weather update: updates Engine's `SkyWeather`, wind,
    /// rain-particle shelter gating, camera-centered Star-Ash drift, and high-altitude
    /// Pale Crown shooting stars.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        world: &mut World,
        continent: &Continent,
        world_time_hours: f32,
        eye: Vec3,
        forward: Vec3,
        sheltered: bool,
        has_atmosphere: bool,
        fallback_air: f32,
        dt: f32,
    ) -> EngineResult<WeatherTick> {
        let state = evaluate_at(
            &self.file,
            world_time_hours,
            continent,
            eye.x,
            eye.z,
            self.override_kind,
            sheltered,
        );
        self.last_state = state;

        // 1. Drive Engine's PhysicalSky weather, rain particle shelter gating, and wind.
        let mut crown_dir: Option<Vec3> = None;
        if let Some(mut sky) = world.physical_sky() {
            sky.weather = state.sky_weather(has_atmosphere, fallback_air);
            // Locate the Pale Crown moon direction (second moon in light.json, or first fallback).
            let moons = world.moons();
            let views = sky.moon_views(moons);
            crown_dir = views.get(1).or_else(|| views.first()).map(|v| v.moon.dir);
            world.set_physical_sky(Some(sky));
        }
        world.set_rain_particles(!sheltered);
        world.set_wind(state.wind)?;

        // 2. Camera-centered Star-Ash drift emitters (only outdoors on clear Star-Ash nights).
        self.update_star_ash(world, &state, eye, forward)?;

        // 3. One-time subtle atmospheric notice when a Star-Ash night begins.
        let notice = if state.star_ash_intensity > 0.25
            && self.noticed_star_ash_night != Some(state.night_id)
        {
            self.noticed_star_ash_night = Some(state.night_id);
            Some("Fine silver Star-Ash drifts down from the Pale Crown.")
        } else {
            None
        };

        // 4. High-altitude Pale Crown shooting stars.
        self.update_shooting_stars(world, &state, eye, forward, crown_dir, dt)?;

        Ok(WeatherTick {
            state,
            notice,
            active_meteors: self.meteors.len(),
        })
    }

    fn update_star_ash(
        &mut self,
        world: &mut World,
        state: &WeatherState,
        eye: Vec3,
        forward: Vec3,
    ) -> EngineResult<()> {
        let intensity = state.star_ash_intensity;
        if intensity <= 0.05 || state.sheltered {
            if let Some(id) = self.star_ash_motes.take() {
                if world.particles_mut().is_running(id) {
                    let _ = world.particles_mut().stop(id);
                }
            }
            if let Some(id) = self.star_ash_glints.take() {
                if world.particles_mut().is_running(id) {
                    let _ = world.particles_mut().stop(id);
                }
            }
            self.star_ash_level = 0.0;
            return Ok(());
        }

        let fwd_xz = Vec3::new(forward.x, 0.0, forward.z).normalize_or(Vec3::Z);
        let center = eye + fwd_xz * 8.0 + Vec3::Y * 4.5;

        let alive = self
            .star_ash_motes
            .is_some_and(|id| world.particles_mut().is_running(id))
            && self
                .star_ash_glints
                .is_some_and(|id| world.particles_mut().is_running(id));
        let needs_restart = !alive || (intensity - self.star_ash_level).abs() > 0.22;

        if !needs_restart {
            if let Some(id) = self.star_ash_motes {
                world.particles_mut().set_emitter_position(id, center)?;
            }
            if let Some(id) = self.star_ash_glints {
                world.particles_mut().set_emitter_position(id, center)?;
            }
            return Ok(());
        }

        let was_off = self.star_ash_level <= 0.05;
        if let Some(id) = self.star_ash_motes.take() {
            let _ = world.particles_mut().stop(id);
        }
        if let Some(id) = self.star_ash_glints.take() {
            let _ = world.particles_mut().stop(id);
        }

        let cfg = &self.file.star_ash;
        let [mr, mg, mb] = cfg.mote_color;
        let [gr, gg, gb] = cfg.glint_color;
        let drift_x = 0.24 * state.wind.max(0.35);
        let drift_z = 0.14 * state.wind.max(0.35);

        let motes = ParticleEmitter::new(center)
            .with_rate((cfg.mote_rate * intensity).max(1.5))
            .with_shape(ParticleShape::Sphere)
            .with_spread(Vec3::new(15.0, 5.5, 15.0))
            .with_velocity(Vec3::new(drift_x, -0.38, drift_z))
            .with_velocity_jitter(Vec3::new(0.18, 0.12, 0.18))
            .with_silhouette(ParticleSilhouette::SoftOrb)
            .with_blend(ParticleBlend::Alpha)
            .with_color(Color::rgba(mr, mg, mb, 170))
            .with_secondary_color(Color::rgba(
                (mr as f32 * 0.88) as u8,
                (mg as f32 * 0.90) as u8,
                (mb as f32 * 0.94) as u8,
                40,
            ))
            .with_size(0.048)
            .with_size_variation(0.45)
            .with_size_over_life(SizeOverLife::FadeInOut)
            .with_lifetime(7.5)
            .with_turbulence(0.35)
            .with_drag(0.45)
            .with_lighting(0.22);

        let glints = ParticleEmitter::new(center)
            .with_rate((cfg.glint_rate * intensity).max(0.4))
            .with_shape(ParticleShape::Sphere)
            .with_spread(Vec3::new(14.0, 5.0, 14.0))
            .with_velocity(Vec3::new(drift_x * 0.9, -0.34, drift_z * 0.9))
            .with_velocity_jitter(Vec3::new(0.16, 0.10, 0.16))
            .with_silhouette(ParticleSilhouette::SoftOrb)
            .with_blend(ParticleBlend::Additive)
            .with_color(Color::rgba(gr, gg, gb, 165))
            .with_secondary_color(Color::rgba(mr, mg, mb, 25))
            .with_size(0.032)
            .with_size_variation(0.35)
            .with_size_over_life(SizeOverLife::FadeInOut)
            .with_lifetime(3.4)
            .with_turbulence(0.30)
            .with_drag(0.40)
            .with_emissive_intensity(cfg.glint_emissive.min(MAX_HDR_GLOW));

        self.star_ash_motes = Some(world.particles_mut().start(motes)?);
        self.star_ash_glints = Some(world.particles_mut().start(glints)?);
        self.star_ash_level = intensity;

        // Seed the air with a sparse initial spread when Star-Ash activates so a newly
        // loaded night (or short calibration capture) already shows gentle ambient drift.
        if was_off {
            let prewarm_motes = motes
                .at(eye + fwd_xz * 9.0 + Vec3::Y * 2.4)
                .with_spread(Vec3::new(13.0, 4.2, 13.0))
                .with_mode(ParticleMode::Burst)
                .with_burst_count((26.0 * intensity).round().clamp(8.0, 32.0) as u32)
                .with_lifetime(6.0);
            world.particles_mut().burst(prewarm_motes)?;

            let prewarm_glints = glints
                .at(eye + fwd_xz * 9.0 + Vec3::Y * 2.6)
                .with_spread(Vec3::new(12.0, 3.8, 12.0))
                .with_mode(ParticleMode::Burst)
                .with_burst_count((5.0 * intensity).round().clamp(2.0, 6.0) as u32)
                .with_lifetime(3.0);
            world.particles_mut().burst(prewarm_glints)?;
        }
        Ok(())
    }

    fn update_shooting_stars(
        &mut self,
        world: &mut World,
        state: &WeatherState,
        eye: Vec3,
        forward: Vec3,
        crown_dir: Option<Vec3>,
        dt: f32,
    ) -> EngineResult<()> {
        let cfg = &self.file.shooting_stars;
        let allowed = shooting_stars_allowed(cfg, state);

        // Advance and update existing streaks (or clear immediately if suppressed).
        let mut i = 0;
        while i < self.meteors.len() {
            self.meteors[i].age += dt;
            let segs = if allowed {
                self.meteors[i].track.segments(eye, self.meteors[i].age)
            } else {
                None
            };
            if let Some(segs) = segs {
                let ids = self.meteors[i].lines;
                for (k, (a, b, width, glow, opacity, col)) in segs.into_iter().enumerate() {
                    if let Some(line) = world.fx_lines_mut().get_mut(ids[k]) {
                        line.points.clear();
                        line.points.push(a);
                        line.points.push(b);
                        line.width = width;
                        line.glow = glow;
                        line.opacity = opacity;
                        line.color = col;
                    }
                }
                i += 1;
            } else {
                let expired = self.meteors.swap_remove(i);
                for id in expired.lines {
                    world.fx_lines_mut().remove(id);
                }
            }
        }

        if !allowed {
            return Ok(());
        }

        // Countdown to next streak; speed up smoothly when Star-Ash is active.
        let interval = if state.star_ash_intensity > 0.25 {
            cfg.star_ash_interval_s
        } else {
            cfg.normal_interval_s
        };
        if self.next_meteor_s > interval[1] {
            self.next_meteor_s = lerp(interval[0], interval[1], next_unit(&mut self.rng));
        }

        self.next_meteor_s -= dt;
        if self.next_meteor_s <= 0.0 && self.meteors.len() < MAX_ACTIVE_METEORS {
            let forced_aim = if self.override_kind == Some(WeatherOverride::StarAsh)
                && !self.forced_star_spawned
            {
                self.forced_star_spawned = true;
                Some(forward)
            } else {
                None
            };
            let track = ShootingStarTrack::spawn(&mut self.rng, cfg, crown_dir, forced_aim);
            let initial_age = if forced_aim.is_some() { 0.04 } else { 0.01 };
            if let Some(segs) = track.segments(eye, initial_age) {
                let mut ids = [None; METEOR_SEGMENTS];
                for (k, (a, b, width, glow, opacity, col)) in segs.into_iter().enumerate() {
                    let line = FxLine::open(vec![a, b], col)
                        .width(width)
                        .glow(glow)
                        .opacity(opacity);
                    ids[k] = Some(world.fx_lines_mut().spawn(line)?);
                }
                self.meteors.push(ActiveMeteor {
                    track,
                    age: initial_age,
                    lines: ids.map(|id| id.expect("all 4 segments spawned")),
                });
            }
            self.next_meteor_s = lerp(interval[0], interval[1], next_unit(&mut self.rng));
        }
        Ok(())
    }
}

// ------------------------------------------------------------ pure helpers

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn bell(hour: f32, center: f32, half_width: f32) -> f32 {
    let mut d = (hour - center).rem_euclid(24.0);
    if d > 12.0 {
        d = 24.0 - d;
    }
    if d >= half_width {
        0.0
    } else {
        let x = d / half_width;
        let c = (1.0 - x * x).max(0.0);
        c * c
    }
}

fn dir_from_az_el(az: f32, el: f32) -> Vec3 {
    let ce = el.cos();
    Vec3::new(az.sin() * ce, el.sin(), az.cos() * ce).normalize()
}

fn clamp_elevation(dir: Vec3, el_min: f32, el_max: f32) -> Vec3 {
    let az = dir.x.atan2(dir.z);
    let el = dir.y.clamp(-1.0, 1.0).asin().clamp(el_min, el_max);
    dir_from_az_el(az, el)
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn hash_unit(x: u64) -> f32 {
    let bits = splitmix64(x) >> 40;
    bits as f32 / (1u32 << 24) as f32
}

fn next_unit(state: &mut u64) -> f32 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    hash_unit(*state)
}

// ------------------------------------------------------------------ unit tests

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn data_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
    }

    fn load_weather() -> WeatherFile {
        WeatherFile::load(&data_dir().join("world/veridia/weather.json")).unwrap()
    }

    #[test]
    fn weather_file_loads_and_covers_every_veridia_region() {
        let wf = load_weather();
        let map = solvane_areas::world::WorldMap::load(&data_dir(), "veridia").unwrap();
        for region in &map.regions {
            assert!(
                wf.regions.contains_key(&region.biome),
                "weather.json missing Veridia region biome {:?}",
                region.biome
            );
        }
        for biome in wf.regions.keys() {
            assert!(
                map.regions.iter().any(|r| &r.biome == biome),
                "weather.json names unknown Veridia region {:?}",
                biome
            );
        }
        assert!(wf.star_ash.glint_emissive <= MAX_HDR_GLOW);
        assert!(1.0 + wf.star_ash.anomaly_boost_max <= MAX_HDR_GLOW);
        assert!(wf.shooting_stars.glow <= MAX_HDR_GLOW);
    }

    #[test]
    fn deterministic_progression_and_smooth_temporal_continuity() {
        let wf = load_weather();
        // Same inputs always produce identical output.
        let a = evaluate_weather(&wf, 16.4, [("suncoast_downs", 1.0)], None, false);
        let b = evaluate_weather(&wf, 16.4, [("suncoast_downs", 1.0)], None, false);
        assert_eq!(a, b);
        // Day 0 afternoon on Suncoast starts clear so default daytime demos remain crisp.
        assert_eq!(a.kind, WeatherKind::Clear);
        assert_eq!(a.sky.rain, 0.0);

        // Step in fine increments (0.05 world hours = 9 real seconds) across 48 world hours
        // and verify zero abrupt pops in cover, rain, wind, or haze_mult.
        let mut prev =
            evaluate_weather(&wf, 0.0, [("valenport_the_harbor_wards", 1.0)], None, false);
        let mut saw_rain = false;
        let mut saw_clear = false;
        let mut saw_overcast = false;
        for step in 1..=960 {
            let t = step as f32 * 0.05;
            let cur = evaluate_weather(&wf, t, [("valenport_the_harbor_wards", 1.0)], None, false);
            assert!(
                (cur.sky.cover - prev.sky.cover).abs() < 0.08,
                "abrupt cover jump at t={t}: {} -> {}",
                prev.sky.cover,
                cur.sky.cover
            );
            assert!(
                (cur.sky.rain - prev.sky.rain).abs() < 0.08,
                "abrupt rain jump at t={t}: {} -> {}",
                prev.sky.rain,
                cur.sky.rain
            );
            assert!(
                (cur.wind - prev.wind).abs() < 0.12,
                "abrupt wind jump at t={t}: {} -> {}",
                prev.wind,
                cur.wind
            );
            assert!(
                (cur.haze_mult - prev.haze_mult).abs() < 0.08,
                "abrupt haze jump at t={t}: {} -> {}",
                prev.haze_mult,
                cur.haze_mult
            );
            saw_rain |= cur.sky.rain > 0.5;
            saw_clear |= cur.kind == WeatherKind::Clear;
            saw_overcast |= cur.kind == WeatherKind::Overcast;
            prev = cur;
        }
        assert!(saw_rain && saw_clear && saw_overcast);
    }

    #[test]
    fn smooth_continuity_across_region_borders() {
        let wf = load_weather();
        // Walk from Valenport (coastal) into Red Crags (arid) via smooth border weights.
        let t = 9.5; // Squall window on coast, dry on arid crags.
        let mut prev = evaluate_weather(
            &wf,
            t,
            [
                ("valenport_the_harbor_wards", 1.0),
                ("grom_vash_the_red_crags", 0.0),
            ],
            None,
            false,
        );
        for i in 1..=40 {
            let w = i as f32 / 40.0;
            let cur = evaluate_weather(
                &wf,
                t,
                [
                    ("valenport_the_harbor_wards", 1.0 - w),
                    ("grom_vash_the_red_crags", w),
                ],
                None,
                false,
            );
            assert!((cur.sky.rain - prev.sky.rain).abs() < 0.04);
            assert!((cur.sky.cover - prev.sky.cover).abs() < 0.04);
            assert!((cur.wind - prev.wind).abs() < 0.06);
            prev = cur;
        }
    }

    #[test]
    fn arid_regions_are_significantly_drier_than_coastal_and_highland() {
        let wf = load_weather();
        let mean_rain = |biome: &str| -> f32 {
            let n = 480;
            let sum: f32 = (0..n)
                .map(|i| {
                    evaluate_weather(&wf, i as f32 * 0.25, [(biome, 1.0)], None, false)
                        .sky
                        .rain
                })
                .sum();
            sum / n as f32
        };
        let coastal = mean_rain("valenport_the_harbor_wards");
        let highland = mean_rain("oakhaven_the_pineward_march");
        let arid = mean_rain("grom_vash_the_red_crags");
        assert!(
            coastal > arid * 3.0,
            "expected coastal ({coastal:.4}) significantly wetter than arid ({arid:.4})"
        );
        assert!(
            highland > arid * 2.0,
            "expected highland ({highland:.4}) wetter than arid ({arid:.4})"
        );
    }

    #[test]
    fn star_ash_gated_to_clear_nights_and_zero_indoors_or_daytime() {
        let wf = load_weather();
        // Forced star_ash at night outdoors -> full intensity.
        let night = evaluate_weather(
            &wf,
            23.0,
            [("oakhaven_the_pineward_march", 1.0)],
            Some(WeatherOverride::StarAsh),
            false,
        );
        assert!(night.night_weight > 0.9);
        assert!(night.sky.cover < 0.35);
        assert!((night.star_ash_intensity - 1.0).abs() < 1e-3);

        // Forced star_ash indoors/underground -> strictly 0.
        let underground = evaluate_weather(
            &wf,
            23.0,
            [("oakhaven_the_pineward_march", 1.0)],
            Some(WeatherOverride::StarAsh),
            true,
        );
        assert_eq!(underground.star_ash_intensity, 0.0);
        assert_eq!(underground.sky.rain, 0.0);

        // Forced star_ash at noon -> strictly 0.
        let noon = evaluate_weather(
            &wf,
            12.0,
            [("oakhaven_the_pineward_march", 1.0)],
            Some(WeatherOverride::StarAsh),
            false,
        );
        assert_eq!(noon.star_ash_intensity, 0.0);

        // Rainy/overcast night -> strictly 0.
        let rainy_night = evaluate_weather(
            &wf,
            23.0,
            [("valenport_the_harbor_wards", 1.0)],
            Some(WeatherOverride::Squall),
            false,
        );
        assert_eq!(rainy_night.star_ash_intensity, 0.0);

        // Across 1000 Solvanic nights, natural Star-Ash night roll lands near 1 in 4–5 (~22%).
        let hits = (0..1000)
            .filter(|&n| is_star_ash_night(wf.seed, n, wf.star_ash.night_chance))
            .count();
        assert!(
            (170..=270).contains(&hits),
            "expected ~22% Star-Ash nights, got {hits}/1000"
        );
    }

    #[test]
    fn shooting_stars_stay_high_in_sky_dome_and_suppressed_in_rain_or_day() {
        let wf = load_weather();
        let cfg = &wf.shooting_stars;
        let eye = Vec3::new(100.0, 25.0, -200.0);
        let mut rng = wf.seed;

        for _ in 0..80 {
            let track = ShootingStarTrack::spawn(
                &mut rng,
                cfg,
                Some(Vec3::new(-0.3, 0.65, 0.7).normalize()),
                None,
            );
            assert!(
                (cfg.radius_m[0]..=cfg.radius_m[1]).contains(&track.radius_m),
                "radius out of bounds: {}",
                track.radius_m
            );
            assert!((cfg.duration_s[0]..=cfg.duration_s[1]).contains(&track.duration_s));
            assert!(track.glow <= MAX_HDR_GLOW);
            for step in 0..=10 {
                let u = step as f32 / 10.0;
                let p = track.point_at(eye, u);
                let rel = p - eye;
                let dist = rel.length();
                let el_deg = (rel.y / dist).asin().to_degrees();
                assert!(
                    dist >= 350.0 && dist <= 500.0,
                    "shooting star distance must stay on far sky dome: {dist}"
                );
                assert!(
                    el_deg >= cfg.elevation_deg[0] - 0.5 && el_deg <= cfg.elevation_deg[1] + 0.5,
                    "shooting star elevation {el_deg:.1}° outside high sky dome"
                );
                assert!(p.y > eye.y + 120.0, "shooting star must never reach ground");
            }
        }

        // Gating checks: allowed on clear night, suppressed in rain, daylight, or sheltered.
        let clear_night = evaluate_weather(
            &wf,
            23.0,
            [("oakhaven_the_pineward_march", 1.0)],
            Some(WeatherOverride::StarAsh),
            false,
        );
        assert!(shooting_stars_allowed(cfg, &clear_night));

        let rainy_night = evaluate_weather(
            &wf,
            23.0,
            [("valenport_the_harbor_wards", 1.0)],
            Some(WeatherOverride::Rain),
            false,
        );
        assert!(!shooting_stars_allowed(cfg, &rainy_night));

        let day = evaluate_weather(
            &wf,
            13.0,
            [("suncoast_downs", 1.0)],
            Some(WeatherOverride::Clear),
            false,
        );
        assert!(!shooting_stars_allowed(cfg, &day));

        let sheltered = evaluate_weather(
            &wf,
            23.0,
            [("oakhaven_the_pineward_march", 1.0)],
            Some(WeatherOverride::StarAsh),
            true,
        );
        assert!(!shooting_stars_allowed(cfg, &sheltered));
    }

    #[test]
    fn weather_override_parsing() {
        assert_eq!(WeatherOverride::from_setting(None), Ok(None));
        assert_eq!(WeatherOverride::from_setting(Some("")), Ok(None));
        assert_eq!(
            WeatherOverride::from_setting(Some("clear")),
            Ok(Some(WeatherOverride::Clear))
        );
        assert_eq!(
            WeatherOverride::from_setting(Some("OVERCAST")),
            Ok(Some(WeatherOverride::Overcast))
        );
        assert_eq!(
            WeatherOverride::from_setting(Some("rain")),
            Ok(Some(WeatherOverride::Rain))
        );
        assert_eq!(
            WeatherOverride::from_setting(Some("squall")),
            Ok(Some(WeatherOverride::Squall))
        );
        assert_eq!(
            WeatherOverride::from_setting(Some("star_ash")),
            Ok(Some(WeatherOverride::StarAsh))
        );
        assert!(WeatherOverride::from_setting(Some("blizzard")).is_err());
    }
}
