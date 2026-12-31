//! Deterministic regional weather, localized weather spots, storm lightning &
//! speed-of-sound thunder, rare clear-night *Star-Ash* drift, and high-altitude
//! Pale Crown shooting stars (`data/world/veridia/weather.json`).
//!
//! Pure weather evaluation (`evaluate_weather`, `evaluate_weather_at`,
//! `WeatherState`, `ShootingStarTrack`, `WeatherSystem::step_lightning_and_thunder`)
//! is Engine-free beyond math/sky types and unit-tested directly; [`WeatherSystem`]
//! drives Engine's [`SkyWeather`], wind, rain particle gating, broken-window
//! [`RainBreach`] rain intensity, [`Lightning`] flashes, delayed [`Stock::Thunder`]
//! audio, Star-Ash emitters, and tapered [`FxLine`] shooting-star streaks each
//! frame without hitches.

mod fog_bank;
pub use fog_bank::shows_through;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use engine::fx_lines::{FxLine, FxLineId};
use engine::particles::{
    ParticleBlend, ParticleMode, ParticleShape, ParticleSilhouette, SizeOverLife,
};
use engine::prelude::*;
use solvane_base::srgb::Srgb;
use serde::Deserialize;
use solvane_areas::continent::Continent;

use crate::look::Air;

/// Hard HDR ceiling for Star-Ash glints, shooting stars, and pocket anomaly boosts (05 §2.3).
pub const MAX_HDR_GLOW: f32 = 1.8;

/// Maximum simultaneous shooting stars active in the sky dome.
const MAX_ACTIVE_METEORS: usize = 3;

/// Number of tapered `FxLine` segments per shooting star (head -> fading tail).
const METEOR_SEGMENTS: usize = 4;

/// Maximum queued delayed thunder claps waiting on sound propagation.
const MAX_PENDING_THUNDER: usize = 16;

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
    #[serde(default)]
    pub lightning: LightningConfig,
    #[serde(default)]
    pub spots: Vec<WeatherSpot>,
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
#[serde(default)]
pub struct LightningConfig {
    /// Speed of sound in m/s used to delay thunder after a flash (`343.0`).
    pub speed_of_sound_mps: f32,
    /// Maximum horizontal distance (m) at which a storm spot's cloud flashes trigger.
    pub visible_range_m: f32,
    /// Maximum distance (m) at which delayed thunder plays audibly.
    pub audible_range_m: f32,
    /// Cloud discharge altitude above local ground in metres (`[240, 420]`).
    pub cloud_height_m: [f32; 2],
    /// Flash envelope duration in seconds (`[0.24, 0.44]`).
    pub duration_s: [f32; 2],
    /// Angular radius of sheet-lightning cloud backlighting in radians (`0.58`).
    pub spread_rad: f32,
    /// Range (m) of directional wall/ground flash pulse (`420.0`).
    pub light_range_m: f32,
    /// Cool blue-white discharge sRGB tint (`[215, 232, 255]`).
    pub color: [u8; 3],
    /// Probability (`0..=1`) that a strike also renders a brief forked bolt (`0.30`).
    pub bolt_chance: f32,
    /// Minimum outdoor rain intensity required for rare global storm lightning anywhere.
    pub min_rain_global: f32,
    /// Interval in seconds between global squall strikes outside storm spots.
    pub global_interval_s: [f32; 2],
}

impl Default for LightningConfig {
    fn default() -> Self {
        Self {
            speed_of_sound_mps: 343.0,
            visible_range_m: 2200.0,
            audible_range_m: 2000.0,
            cloud_height_m: [240.0, 420.0],
            duration_s: [0.24, 0.44],
            spread_rad: 0.58,
            light_range_m: 420.0,
            color: [215, 232, 255],
            bolt_chance: 0.30,
            min_rain_global: 0.78,
            global_interval_s: [18.0, 42.0],
        }
    }
}

/// Localized weather spot anchored around a map place (e.g. Duskhollow Keep).
/// Inside `radius_m` the spot applies at full weight (`1.0`); between `radius_m`
/// and `radius_m + fade_m` it blends out with C1 smoothstep falloff; beyond
/// `radius_m + fade_m` its weight is exactly `0.0` so the surrounding region is untouched.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeatherSpot {
    pub id: String,
    #[serde(default)]
    pub note: String,
    /// Canonical `map.json` place id resolved at startup so coordinates stay authoritative.
    #[serde(default)]
    pub place: Option<String>,
    /// Fallback `[x, z]` coordinates (also overwritten by [`WeatherFile::resolve_places`]).
    #[serde(default)]
    pub at: [f32; 2],
    /// Inner full-strength radius in metres.
    pub radius_m: f32,
    /// Outer smoothstep fade width in metres beyond `radius_m`.
    pub fade_m: f32,
    #[serde(default = "one")]
    pub rain_bias: f32,
    #[serde(default = "one")]
    pub night_rain_bias: f32,
    #[serde(default)]
    pub night_rain_floor: f32,
    #[serde(default)]
    pub day_rain_floor: f32,
    #[serde(default)]
    pub cover_floor: f32,
    #[serde(default)]
    pub density_floor: f32,
    #[serde(default)]
    pub dark_boost: f32,
    #[serde(default = "one")]
    pub wind_bias: f32,
    #[serde(default)]
    pub fog_boost: f32,
    #[serde(default = "default_lightning_min_rain")]
    pub lightning_min_rain: f32,
    #[serde(default = "default_day_lightning_interval")]
    pub lightning_day_interval_s: [f32; 2],
    #[serde(default = "default_night_lightning_interval")]
    pub lightning_night_interval_s: [f32; 2],
    #[serde(default = "default_lightning_intensity")]
    pub lightning_intensity: [f32; 2],
}

impl WeatherSpot {
    /// Horizontal distance in metres from this spot's centre to `(x, z)`.
    pub fn distance_to(&self, x: f32, z: f32) -> f32 {
        let dx = x - self.at[0];
        let dz = z - self.at[1];
        (dx * dx + dz * dz).sqrt()
    }

    /// C1 smoothstep radial blend weight in `[0.0, 1.0]`.
    /// Returns `1.0` inside `radius_m` and exact `0.0` at and beyond `radius_m + fade_m`.
    pub fn weight_at(&self, x: f32, z: f32) -> f32 {
        let dist = self.distance_to(x, z);
        if dist <= self.radius_m {
            1.0
        } else if dist >= self.radius_m + self.fade_m {
            0.0
        } else {
            1.0 - smoothstep(self.radius_m, self.radius_m + self.fade_m, dist)
        }
    }
}

fn default_lightning_min_rain() -> f32 {
    0.25
}

fn default_day_lightning_interval() -> [f32; 2] {
    [20.0, 45.0]
}

fn default_night_lightning_interval() -> [f32; 2] {
    [8.0, 20.0]
}

fn default_lightning_intensity() -> [f32; 2] {
    [1.1, 1.8]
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
    /// This step is a dust storm where the region has `dust_storms`.
    #[serde(default)]
    pub dust: bool,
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
    /// How thick the `mist` steps of its climate stand here (0..1): from 0.3 on it
    /// shortens everybody's sight, from 0.8 on it is a bank that hides the land (`fog_bank`).
    #[serde(default)]
    pub fog_bank: f32,
    /// How thick the `dust` steps of its climate stand here (0..1): a bank like the fog's, but
    /// brown and with a wind in it. It shortens sight and calls out whoever comes with `fog`.
    #[serde(default)]
    pub dust_storms: f32,
    /// What the storm blows about: red earth unless the region says otherwise.
    #[serde(default = "red_earth")]
    pub storm_color: Srgb,
    /// What falls here falls as snow.
    #[serde(default)]
    pub snow: bool,
}

fn one() -> f32 {
    1.0
}

fn red_earth() -> Srgb {
    Srgb([205, 164, 116])
}

impl WeatherFile {
    /// The weather of the world whose files lie in `world_dir`, with its spots on `map`.
    pub fn of_world(world_dir: &Path, map: &solvane_areas::world::WorldMap) -> Result<Self, String> {
        let mut file = Self::load(&world_dir.join("weather.json"))?;
        file.resolve_places(map)?;
        Ok(file)
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let file: Self = solvane_base::files::read_json(path)?;
        file.validate()
            .and_then(|()| file.validate_banks())
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(file)
    }

    /// Resolve every spot's optional `place` id against the world map's canonical
    /// places so coordinates stay authoritative without duplicating map data.
    pub fn resolve_places(&mut self, map: &solvane_areas::world::WorldMap) -> Result<(), String> {
        for spot in &mut self.spots {
            if let Some(ref place_id) = spot.place {
                let place = map
                    .places
                    .iter()
                    .find(|p| p.id == *place_id)
                    .ok_or_else(|| {
                        format!(
                            "weather spot {:?} references unknown map place {:?}",
                            spot.id, place_id
                        )
                    })?;
                spot.at = place.at;
            }
        }
        Ok(())
    }

    fn validate_banks(&self) -> Result<(), String> {
        let outside = |rc: &RegionClimate| [rc.fog_bank, rc.dust_storms].iter().any(|b| !(0.0..=1.0).contains(b));
        match self.regions.iter().find(|(_, rc)| outside(rc)) {
            Some((region, _)) => Err(format!("region {region:?}: fog_bank and dust_storms go from 0 to 1")),
            None => Ok(()),
        }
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
        let lc = &self.lightning;
        if !(lc.speed_of_sound_mps.is_finite() && lc.speed_of_sound_mps > 50.0) {
            return Err(format!(
                "lightning.speed_of_sound_mps {} must be finite and > 50",
                lc.speed_of_sound_mps
            ));
        }
        if !(lc.visible_range_m.is_finite() && lc.visible_range_m > 0.0) {
            return Err(format!(
                "lightning.visible_range_m {} must be > 0",
                lc.visible_range_m
            ));
        }
        if !(lc.audible_range_m.is_finite() && lc.audible_range_m > 0.0) {
            return Err(format!(
                "lightning.audible_range_m {} must be > 0",
                lc.audible_range_m
            ));
        }
        if lc.cloud_height_m[0] < 50.0 || lc.cloud_height_m[0] >= lc.cloud_height_m[1] {
            return Err(format!(
                "lightning.cloud_height_m {:?} invalid",
                lc.cloud_height_m
            ));
        }
        if lc.duration_s[0] < 0.08
            || lc.duration_s[0] >= lc.duration_s[1]
            || lc.duration_s[1] > 1.5
        {
            return Err(format!(
                "lightning.duration_s {:?} must be within 0.08..=1.5",
                lc.duration_s
            ));
        }
        if !(0.02..=std::f32::consts::PI).contains(&lc.spread_rad) {
            return Err(format!(
                "lightning.spread_rad {} must be within 0.02..=pi",
                lc.spread_rad
            ));
        }
        if !(lc.light_range_m.is_finite() && lc.light_range_m >= 0.0) {
            return Err(format!(
                "lightning.light_range_m {} must be non-negative",
                lc.light_range_m
            ));
        }
        if !(0.0..=1.0).contains(&lc.bolt_chance) {
            return Err(format!(
                "lightning.bolt_chance {} must be within 0..=1",
                lc.bolt_chance
            ));
        }
        if !(0.0..=1.0).contains(&lc.min_rain_global) {
            return Err(format!(
                "lightning.min_rain_global {} must be within 0..=1",
                lc.min_rain_global
            ));
        }
        if lc.global_interval_s[0] <= 0.5 || lc.global_interval_s[0] >= lc.global_interval_s[1] {
            return Err(format!(
                "lightning.global_interval_s {:?} invalid",
                lc.global_interval_s
            ));
        }
        let mut spot_ids = BTreeSet::new();
        for spot in &self.spots {
            if spot.id.trim().is_empty() || !spot_ids.insert(spot.id.as_str()) {
                return Err(format!("duplicate or empty weather spot id {:?}", spot.id));
            }
            if !(spot.at[0].is_finite() && spot.at[1].is_finite()) {
                return Err(format!("weather spot {:?} has non-finite at", spot.id));
            }
            if !(spot.radius_m.is_finite() && spot.radius_m > 0.0)
                || !(spot.fade_m.is_finite() && spot.fade_m > 0.0)
            {
                return Err(format!(
                    "weather spot {:?} must have positive radius_m and fade_m",
                    spot.id
                ));
            }
            if spot.rain_bias <= 0.0 || spot.night_rain_bias <= 0.0 || spot.wind_bias <= 0.0 {
                return Err(format!(
                    "weather spot {:?} biases must be positive",
                    spot.id
                ));
            }
            for (name, v) in [
                ("night_rain_floor", spot.night_rain_floor),
                ("day_rain_floor", spot.day_rain_floor),
                ("cover_floor", spot.cover_floor),
                ("density_floor", spot.density_floor),
                ("dark_boost", spot.dark_boost),
                ("fog_boost", spot.fog_boost),
                ("lightning_min_rain", spot.lightning_min_rain),
            ] {
                if !(0.0..=1.0).contains(&v) {
                    return Err(format!(
                        "weather spot {:?} {name} {v} must be within 0..=1",
                        spot.id
                    ));
                }
            }
            if spot.lightning_day_interval_s[0] <= 0.5
                || spot.lightning_day_interval_s[0] >= spot.lightning_day_interval_s[1]
            {
                return Err(format!(
                    "weather spot {:?} invalid lightning_day_interval_s {:?}",
                    spot.id, spot.lightning_day_interval_s
                ));
            }
            if spot.lightning_night_interval_s[0] <= 0.5
                || spot.lightning_night_interval_s[0] >= spot.lightning_night_interval_s[1]
            {
                return Err(format!(
                    "weather spot {:?} invalid lightning_night_interval_s {:?}",
                    spot.id, spot.lightning_night_interval_s
                ));
            }
            if spot.lightning_intensity[0] <= 0.0
                || spot.lightning_intensity[0] > spot.lightning_intensity[1]
                || spot.lightning_intensity[1] > 5.0
            {
                return Err(format!(
                    "weather spot {:?} invalid lightning_intensity {:?}",
                    spot.id, spot.lightning_intensity
                ));
            }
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherOverride {
    Clear,
    Overcast,
    Fog,
    Dust,
    Rain,
    Squall,
    Storm,
    StarAsh,
}

impl WeatherOverride {
    /// Parse `SOLVANE_WEATHER=clear|overcast|fog|dust|rain|squall|storm|star_ash`.
    /// Empty or unset returns `Ok(None)`; any unknown token returns `Err`.
    pub fn from_setting(setting: Option<&str>) -> Result<Option<Self>, String> {
        let Some(raw) = setting.map(str::trim).filter(|s| !s.is_empty()) else {
            return Ok(None);
        };
        match raw.to_ascii_lowercase().as_str() {
            "clear" => Ok(Some(Self::Clear)),
            "overcast" => Ok(Some(Self::Overcast)),
            "fog" => Ok(Some(Self::Fog)),
            "dust" => Ok(Some(Self::Dust)),
            "rain" => Ok(Some(Self::Rain)),
            "squall" => Ok(Some(Self::Squall)),
            "storm" => Ok(Some(Self::Storm)),
            "star_ash" => Ok(Some(Self::StarAsh)),
            _ => Err(format!(
                "SOLVANE_WEATHER={raw:?}: use clear, overcast, fog, dust, rain, squall, storm, or star_ash"
            )),
        }
    }

    pub fn from_env() -> Result<Option<Self>, String> {
        let val = engine::env::text("SOLVANE_WEATHER");
        Self::from_setting(val.as_deref())
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Clear => "clear",
            Self::Overcast => "overcast",
            Self::Fog => "fog",
            Self::Dust => "dust",
            Self::Rain => "rain",
            Self::Squall => "squall",
            Self::Storm => "storm",
            Self::StarAsh => "star_ash",
        }
    }
}

// ------------------------------------------------------- pure weather evaluation

/// Evaluated weather state at one world time and camera location.
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherState {
    pub kind: WeatherKind,
    pub sky: SkyWeather,
    /// Pre-shelter outdoor rain intensity (`0..=1`), preserved even when
    /// `sheltered == true` zeroes `sky.rain` so indoor broken-window
    /// [`RainBreach`] openings keep blowing storm rain inside.
    pub outdoor_rain: f32,
    /// Strongest active localized weather spot at the sample position, if any.
    pub active_spot: Option<String>,
    pub wind: f32,
    pub haze_mult: f32,
    pub distance_scale_mult: f32,
    pub haze_height_mult: f32,
    pub night_weight: f32,
    pub daylight: f32,
    pub night_id: i64,
    pub star_ash_intensity: f32,
    pub sheltered: bool,
    /// Solid rock also blocks the local lightning pulse. A building may
    /// admit flashes through its windows.
    pub under_rock: bool,
    /// How much of the bank one stands in is dust and not fog (0..1).
    pub dust: f32,
}

impl Default for WeatherState {
    fn default() -> Self {
        Self {
            kind: WeatherKind::Clear,
            sky: SkyWeather::CLEAR,
            outdoor_rain: 0.0,
            active_spot: None,
            wind: 0.55,
            haze_mult: 1.0,
            distance_scale_mult: 1.0,
            haze_height_mult: 1.0,
            night_weight: 0.0,
            daylight: 1.0,
            night_id: 0,
            star_ash_intensity: 0.0,
            sheltered: false,
            under_rock: false,
            dust: 0.0,
        }
    }
}

impl WeatherState {
    /// A roof close enough to shorten the camera arm, or solid rock above
    /// the eye. Ease their union so changing ceiling height cannot expose
    /// a frame of outdoor light between two sheltered spaces.
    pub fn grade_cover(&self, previous: f32, near_roof: bool, dt: f32) -> f32 {
        crate::camera::ease_cover(previous, near_roof || self.under_rock, dt)
    }

    // The bolt remains visible in the sky and its thunder travels through
    // rock, but the flash should not light the walls underground.
    fn local_flash(&self, flash: Lightning) -> Lightning {
        if self.under_rock {
            flash.light_range(0.0)
        } else {
            flash
        }
    }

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

/// Whether solid rock is over `eye`: in a cave, a dungeon or a cellar.
pub fn under_rock(continent: &Continent, eye: Vec3) -> bool {
    continent.rock_above(eye.x, eye.y, eye.z)
        || continent.dungeon_near(eye.to_array()).is_some_and(|w| {
            w.open(eye.to_array()) > 0.0 && continent.height(eye.x, eye.z) - eye.y > 4.0
        })
        || continent.cellars().is_some_and(|c| c.holds(eye.to_array()))
}

/// Evaluate deterministic regional + localized spot weather for a continent at `(eye_x, eye_z)`.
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
    evaluate_weather_at(
        file,
        world_time_hours,
        regions,
        Some([eye_x, eye_z]),
        override_kind,
        sheltered,
    )
}

/// Pure deterministic regional weather evaluation from `(world_time_hours, region weights)`
/// without localized spots (for baseline regional queries and tests).
pub fn evaluate_weather<'a>(
    file: &WeatherFile,
    world_time_hours: f32,
    regions: impl IntoIterator<Item = (&'a str, f32)>,
    override_kind: Option<WeatherOverride>,
    sheltered: bool,
) -> WeatherState {
    evaluate_weather_at(
        file,
        world_time_hours,
        regions,
        None,
        override_kind,
        sheltered,
    )
}

/// Pure deterministic weather evaluation from `(world_time_hours, region weights, optional [x, z])`.
/// When `pos` lies inside a [`WeatherSpot`]'s `radius_m + fade_m`, blends that spot's
/// storm bias smoothly; outside every spot's fade radius, returns the regional weather bit-for-bit.
pub fn evaluate_weather_at<'a>(
    file: &WeatherFile,
    world_time_hours: f32,
    regions: impl IntoIterator<Item = (&'a str, f32)>,
    pos: Option<[f32; 2]>,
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

    let mut active_spot: Option<String> = None;
    let mut best_spot_w = 0.0f32;
    if let Some([x, z]) = pos {
        for spot in &file.spots {
            let w = spot.weight_at(x, z);
            if w > best_spot_w {
                best_spot_w = w;
                active_spot = Some(spot.id.clone());
            }
        }
    }

    let mut sample = if let Some(ov) = override_kind {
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

    if override_kind.is_none() {
        if let Some([x, z]) = pos {
            for spot in &file.spots {
                let w = spot.weight_at(x, z);
                if w > 0.0 {
                    sample = apply_spot_to_sample(&sample, spot, file.seed, t_hours, night_weight, w);
                }
            }
        }
    }

    let outdoor_rain = sample.rain.clamp(0.0, 1.0);
    let rain = if sheltered { 0.0 } else { outdoor_rain };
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
        outdoor_rain,
        active_spot,
        wind: sample.wind.clamp(0.0, 3.5),
        haze_mult: sample.haze_mult.clamp(0.75, 2.2),
        distance_scale_mult: sample.distance_scale_mult.clamp(0.85, 1.6),
        haze_height_mult: sample.haze_height_mult.clamp(0.55, 1.2),
        night_weight,
        daylight,
        night_id,
        star_ash_intensity,
        sheltered,
        under_rock: false,
        dust: (sample.dust / sample.fog.max(0.01)).clamp(0.0, 1.0),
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
    /// The part of `fog` that is dust.
    dust: f32,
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
        dust: 0.0,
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
            dust: 0.0,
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
            dust: l(a.dust, b.dust),
        }
    }

    /// The same with a bank of fog over it, `thick` from 0 to 1: grey, still, and the sun a pale disc.
    fn in_a_bank(self, thick: f32) -> Self {
        let l = |from: f32, to: f32| lerp(from, to, thick);
        Self {
            kind: if thick >= 0.5 { WeatherKind::Mist } else { self.kind },
            cover: l(self.cover, self.cover.max(0.8)),
            dark: l(self.dark, self.dark.max(0.16)),
            sun: l(self.sun, self.sun.min(0.3)),
            fog: self.fog.max(thick),
            wind: l(self.wind, self.wind.min(0.4)),
            haze_mult: l(self.haze_mult, self.haze_mult.max(2.2)),
            haze_height_mult: l(self.haze_height_mult, self.haze_height_mult.min(0.6)),
            ..self
        }
    }

    /// The same with a dust storm over it: the bank of a fog, brown, and blown along.
    fn in_a_dust_storm(self, thick: f32) -> Self {
        let bank = self.in_a_bank(thick);
        Self { wind: lerp(self.wind, self.wind.max(2.2), thick), rain: self.rain * (1.0 - thick), dust: thick, ..bank }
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
        self.dust += other.dust * w;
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
        self.dust *= k;
    }
}

fn spot_storm_sample(
    base: &Sample,
    spot: &WeatherSpot,
    seed: u64,
    t_hours: f32,
    night_weight: f32,
) -> Sample {
    let nw = night_weight.clamp(0.0, 1.0);
    let phase = hash_unit(seed ^ engine::rng::name_hash(0, &spot.id)) * std::f32::consts::TAU;
    // Two incommensurate slow storm swells so rain surges organically rather than holding a flat line.
    let swell = (0.5
        + 0.32 * (t_hours * 1.7 + phase).sin()
        + 0.18 * (t_hours * 3.3 + phase * 1.618).cos())
    .clamp(0.0, 1.0);

    let rain_bias = lerp(spot.rain_bias, spot.night_rain_bias, nw);
    let biased_rain = (base.rain * rain_bias).clamp(0.0, 1.0);
    let day_target = spot.day_rain_floor * (0.35 + 0.85 * swell);
    let night_target = (spot.night_rain_floor + 0.18 * swell).clamp(0.0, 0.98);
    let floor_rain = lerp(day_target, night_target, nw);
    let rain = biased_rain.max(floor_rain).clamp(0.0, 1.0);

    let mut storm = *base;
    storm.rain = rain;
    storm.cover = base.cover.max(spot.cover_floor).clamp(0.0, 1.0);
    storm.density = base.density.max(spot.density_floor).clamp(0.0, 1.0);
    storm.dark = (base.dark + spot.dark_boost * (0.45 + 0.55 * nw)).clamp(0.0, 0.95);
    storm.sun = (base.sun * (1.0 - 0.55 * spot.dark_boost)).clamp(0.05, 1.0);
    storm.fog = (base.fog + spot.fog_boost).clamp(0.0, 0.65);
    storm.wind = (base.wind * spot.wind_bias).clamp(0.0, 3.5);
    storm.haze_mult = (base.haze_mult + 0.16 * (0.4 + 0.6 * nw)).clamp(0.85, 2.2);
    storm.distance_scale_mult = (base.distance_scale_mult + 0.08).clamp(0.85, 1.6);
    storm.haze_height_mult = (base.haze_height_mult * 0.92).clamp(0.55, 1.2);
    storm.kind = classify_kind(&storm, storm.kind);
    storm
}

fn apply_spot_to_sample(
    base: &Sample,
    spot: &WeatherSpot,
    seed: u64,
    t_hours: f32,
    night_weight: f32,
    weight: f32,
) -> Sample {
    if weight <= 0.0 {
        return *base;
    }
    let storm = spot_storm_sample(base, spot, seed, t_hours, night_weight);
    let mut out = Sample::lerp(base, &storm, weight.clamp(0.0, 1.0));
    out.kind = classify_kind(&out, out.kind);
    out
}

/// Fog and rain of a forced weather, as `sky.fog` and `outdoor_rain` have them.
pub fn forced_fog_and_rain(ov: WeatherOverride) -> [f32; 2] {
    let s = override_sample(ov);
    [s.fog, s.rain]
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
            dust: 0.0,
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
            dust: 0.0,
        },
        WeatherOverride::Fog => override_sample(WeatherOverride::Overcast).in_a_bank(1.0),
        WeatherOverride::Dust => override_sample(WeatherOverride::Clear).in_a_dust_storm(1.0),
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
            dust: 0.0,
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
            dust: 0.0,
        },
        WeatherOverride::Storm => Sample {
            kind: WeatherKind::Squall,
            cover: 0.99,
            density: 0.96,
            dark: 0.72,
            sun: 0.06,
            fog: 0.28,
            rain: 0.95,
            wind: 2.10,
            haze_mult: 1.72,
            distance_scale_mult: 1.26,
            haze_height_mult: 0.78,
            dust: 0.0,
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
            dust: 0.0,
        },
    }
}

fn classify_kind(s: &Sample, fallback: WeatherKind) -> WeatherKind {
    if s.rain >= 0.70 {
        WeatherKind::Squall
    } else if s.rain >= 0.15 {
        WeatherKind::Rain
    } else if s.fog >= 0.5 {
        WeatherKind::Mist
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

    let bank = rc.map_or(0.0, |r| r.fog_bank);
    let misty = |s: &Sample| if s.kind == WeatherKind::Mist { 1.0 } else { 0.0 };
    let thick = bank * lerp(misty(&cur), misty(&next), blend);
    if thick > 0.0 {
        s = s.in_a_bank(thick);
    }
    let dusty = |slot: u64| if profile.sequence[(slot % profile.sequence.len() as u64) as usize].dust { 1.0 } else { 0.0 };
    let blown = rc.map_or(0.0, |r| r.dust_storms) * lerp(dusty(slot), dusty(slot + 1), blend);
    if blown > 0.0 {
        s = s.in_a_dust_storm(blown);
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

/// One delayed thunder clap travelling at the speed of sound after a lightning flash.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PendingThunder {
    /// Remaining propagation delay in seconds (`dist_m / speed_of_sound_mps`).
    pub delay_s: f32,
    /// World position of the storm discharge / bolt foot.
    pub position: Vec3,
    /// Distance in metres from observer to discharge when the strike fired.
    pub dist_m: f32,
    /// Relative storm strike intensity (`~1.0..1.8`).
    pub strength: f32,
    /// Deterministic seed for subtle pitch variation.
    pub seed: u64,
}

/// Pure emitted lightning strike ready for Engine's [`World::trigger_lightning`].
#[derive(Debug, Clone)]
pub struct LightningStrike {
    /// Source [`WeatherSpot`] id (`None` for global squall or forced `SOLVANE_WEATHER=storm`).
    pub spot_id: Option<String>,
    pub flash: Lightning,
    pub thunder: Option<PendingThunder>,
}

struct SpotStormTracker {
    next_strike_s: f32,
}

/// Output of one per-frame [`WeatherSystem::update`] tick.
#[derive(Debug, Clone)]
pub struct WeatherTick {
    pub state: WeatherState,
    /// One-time subtle atmospheric message when a Star-Ash night begins.
    pub notice: Option<&'static str>,
    pub active_meteors: usize,
    /// Number of lightning flashes triggered on this frame.
    pub strikes_fired: usize,
    /// Number of delayed thunder claps played on this frame.
    pub thunders_played: usize,
}

/// Lightweight per-frame weather, storm lightning/thunder, Star-Ash, and shooting-star controller.
pub struct WeatherSystem {
    file: WeatherFile,
    override_kind: Option<WeatherOverride>,
    star_ash_motes: Option<EmitterId>,
    star_ash_glints: Option<EmitterId>,
    star_ash_level: f32,
    noticed_star_ash_night: Option<i64>,
    meteors: Vec<ActiveMeteor>,
    next_meteor_s: f32,
    spot_trackers: Vec<SpotStormTracker>,
    global_lightning_s: f32,
    forced_storm_flash_s: f32,
    forced_storm_first_fired: bool,
    pending_thunder: Vec<PendingThunder>,
    lightning_strikes: u32,
    peak_lightning_level: f32,
    rng: u64,
    forced_star_spawned: bool,
    last_state: WeatherState,
    fog_bank: fog_bank::FogBank,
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
        let spot_trackers = file
            .spots
            .iter()
            .map(|spot| SpotStormTracker {
                next_strike_s: lerp(
                    spot.lightning_night_interval_s[0],
                    spot.lightning_night_interval_s[1],
                    next_unit(&mut rng),
                ) * 0.25,
            })
            .collect();
        let global_lightning_s = lerp(
            file.lightning.global_interval_s[0],
            file.lightning.global_interval_s[1],
            next_unit(&mut rng),
        ) * 0.4;
        Self {
            file,
            override_kind,
            star_ash_motes: None,
            star_ash_glints: None,
            star_ash_level: 0.0,
            noticed_star_ash_night: None,
            meteors: Vec::with_capacity(MAX_ACTIVE_METEORS),
            next_meteor_s: first_wait,
            spot_trackers,
            global_lightning_s,
            forced_storm_flash_s: 0.50,
            forced_storm_first_fired: false,
            pending_thunder: Vec::with_capacity(MAX_PENDING_THUNDER),
            lightning_strikes: 0,
            peak_lightning_level: 0.0,
            rng,
            forced_star_spawned: false,
            last_state: WeatherState::default(),
            fog_bank: Default::default(),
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
        if kind == Some(WeatherOverride::Storm) {
            self.forced_storm_flash_s = 0.50;
            self.forced_storm_first_fired = false;
        }
        if kind == Some(WeatherOverride::StarAsh) {
            self.forced_star_spawned = false;
        }
    }

    pub fn last_state(&self) -> &WeatherState {
        &self.last_state
    }

    /// Delayed thunder claps currently propagating toward the observer.
    pub fn pending_thunder(&self) -> &[PendingThunder] {
        &self.pending_thunder
    }

    /// Total lightning strikes triggered in this session.
    pub fn lightning_strikes(&self) -> u32 {
        self.lightning_strikes
    }

    /// Peak instantaneous `world.lightning_level()` observed in this session.
    pub fn peak_lightning_level(&self) -> f32 {
        self.peak_lightning_level
    }

    /// Resolve shelter for both startup and live weather. The camera's
    /// short roof probe handles buildings but can miss a high cavern vault.
    pub fn sample(
        &self,
        continent: &Continent,
        world_time_hours: f32,
        eye: Vec3,
        indoors: bool,
    ) -> WeatherState {
        let under_rock = under_rock(continent, eye);
        let mut state = evaluate_at(
            &self.file,
            world_time_hours,
            continent,
            eye.x,
            eye.z,
            self.override_kind,
            indoors || under_rock || crate::towns::under_dome(continent, eye),
        );
        if under_rock {
            state.under_rock = true;
            state.sky.fog = 0.0;
            state.wind = 0.0;
        }
        state
    }

    /// Pure deterministic lightning & delayed speed-of-sound thunder step.
    /// Evaluates distant storm spots within `visible_range_m` even when the
    /// observer stands outside the spot's rain fade, plus global squalls and
    /// forced `SOLVANE_WEATHER=storm` calibration flashes.
    #[allow(clippy::too_many_arguments)]
    pub fn step_lightning_and_thunder(
        &mut self,
        eye: Vec3,
        forward: Vec3,
        local_state: &WeatherState,
        ground_y_at: impl Fn(f32, f32) -> f32,
        spot_center_rain: impl Fn(&WeatherFile, &WeatherSpot) -> f32,
        dt: f32,
    ) -> (Vec<LightningStrike>, Vec<PendingThunder>) {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let cfg = self.file.lightning.clone();
        let flash_col = Color::rgb(cfg.color[0], cfg.color[1], cfg.color[2]);

        // 1. Advance queued speed-of-sound thunder delays and collect ready claps.
        let mut due_thunder = Vec::new();
        let mut i = 0;
        while i < self.pending_thunder.len() {
            self.pending_thunder[i].delay_s -= dt;
            if self.pending_thunder[i].delay_s <= 0.0 {
                let t = self.pending_thunder.swap_remove(i);
                if t.dist_m <= cfg.audible_range_m {
                    due_thunder.push(t);
                }
            } else {
                i += 1;
            }
        }

        let mut strikes = Vec::new();
        let queue_thunder = |pending: &mut Vec<PendingThunder>, t: PendingThunder| {
            if pending.len() >= MAX_PENDING_THUNDER {
                pending.remove(0);
            }
            pending.push(t);
        };

        // 2. Forced `SOLVANE_WEATHER=storm`: deterministic early flash ahead of the
        // camera (~0.50 s -> bright peak on frame 32 at 60 FPS), then periodic flashes.
        if self.override_kind == Some(WeatherOverride::Storm) {
            self.forced_storm_flash_s -= dt;
            if self.forced_storm_flash_s <= 0.0 {
                let first = !self.forced_storm_first_fired;
                self.forced_storm_first_fired = true;
                self.forced_storm_flash_s = lerp(3.5, 6.5, next_unit(&mut self.rng));

                let fwd_xz = Vec3::new(forward.x, 0.0, forward.z).normalize_or(Vec3::Z);
                let right_xz = Vec3::new(fwd_xz.z, 0.0, -fwd_xz.x);
                let ahead = if first {
                    235.0
                } else {
                    lerp(180.0, 320.0, next_unit(&mut self.rng))
                };
                let lateral = if first {
                    18.0
                } else {
                    lerp(-95.0, 95.0, next_unit(&mut self.rng))
                };
                let sx = eye.x + fwd_xz.x * ahead + right_xz.x * lateral;
                let sz = eye.z + fwd_xz.z * ahead + right_xz.z * lateral;
                let ground_y = ground_y_at(sx, sz);
                let cloud_h = if first {
                    lerp(cfg.cloud_height_m[0], cfg.cloud_height_m[1], 0.30)
                } else {
                    lerp(cfg.cloud_height_m[0], cfg.cloud_height_m[1], next_unit(&mut self.rng))
                };
                let pos = Vec3::new(sx, ground_y + cloud_h, sz);
                let intensity = if first {
                    1.75
                } else {
                    lerp(1.25, 1.80, next_unit(&mut self.rng))
                };
                let duration = if first {
                    0.40
                } else {
                    lerp(cfg.duration_s[0], cfg.duration_s[1], next_unit(&mut self.rng))
                };
                let strike_seed = engine::rng::SplitMix64(self.rng).next_u64();
                let _ = next_unit(&mut self.rng);
                let has_bolt = first || next_unit(&mut self.rng) < cfg.bolt_chance.max(0.55);
                let bolt_end_y = ground_y + lerp(16.0, 38.0, next_unit(&mut self.rng));

                let mut flash = Lightning::at(pos)
                    .intensity(intensity)
                    .color(flash_col)
                    .spread_rad(cfg.spread_rad)
                    .duration(duration)
                    .light_range(cfg.light_range_m);
                if has_bolt {
                    flash = flash.with_bolt(strike_seed).bolt_end_y(bolt_end_y);
                }
                let sound_pos = if has_bolt {
                    Vec3::new(pos.x, bolt_end_y, pos.z)
                } else {
                    pos
                };
                let dist_m = sound_pos.distance(eye);
                let thunder = (dist_m <= cfg.audible_range_m).then_some(PendingThunder {
                    delay_s: dist_m / cfg.speed_of_sound_mps,
                    position: sound_pos,
                    dist_m,
                    strength: intensity,
                    seed: strike_seed,
                });
                if let Some(t) = thunder {
                    queue_thunder(&mut self.pending_thunder, t);
                }
                strikes.push(LightningStrike {
                    spot_id: local_state.active_spot.clone(),
                    flash,
                    thunder,
                });
            }
            return (strikes, due_thunder);
        }

        // Explicit fair/overcast/Star-Ash overrides suppress storm lightning.
        if matches!(
            self.override_kind,
            Some(WeatherOverride::Clear | WeatherOverride::Overcast | WeatherOverride::StarAsh)
        ) {
            return (strikes, due_thunder);
        }

        // 3. Per-spot distant & local storm lightning (visible up to `visible_range_m`,
        // even when the observer is outside the spot's rain fade in the surrounding fen).
        for idx in 0..self.file.spots.len() {
            let spot = &self.file.spots[idx];
            let dist_xz = spot.distance_to(eye.x, eye.z);
            if dist_xz > cfg.visible_range_m {
                continue;
            }
            let spot_rain = spot_center_rain(&self.file, spot);
            if spot_rain < spot.lightning_min_rain {
                continue;
            }
            let iv_min = lerp(
                spot.lightning_day_interval_s[0],
                spot.lightning_night_interval_s[0],
                local_state.night_weight,
            );
            let iv_max = lerp(
                spot.lightning_day_interval_s[1],
                spot.lightning_night_interval_s[1],
                local_state.night_weight,
            );
            let tracker = &mut self.spot_trackers[idx];
            if tracker.next_strike_s > iv_max {
                tracker.next_strike_s = lerp(iv_min, iv_max, next_unit(&mut self.rng));
            }
            tracker.next_strike_s -= dt;
            if tracker.next_strike_s <= 0.0 {
                tracker.next_strike_s = lerp(iv_min, iv_max, next_unit(&mut self.rng));

                let r = spot.radius_m * 0.72 * next_unit(&mut self.rng).sqrt();
                let theta = next_unit(&mut self.rng) * std::f32::consts::TAU;
                let sx = spot.at[0] + theta.cos() * r;
                let sz = spot.at[1] + theta.sin() * r;
                let ground_y = ground_y_at(sx, sz);
                let cloud_h = lerp(
                    cfg.cloud_height_m[0],
                    cfg.cloud_height_m[1],
                    next_unit(&mut self.rng),
                );
                let pos = Vec3::new(sx, ground_y + cloud_h, sz);
                let intensity = lerp(
                    spot.lightning_intensity[0],
                    spot.lightning_intensity[1],
                    next_unit(&mut self.rng),
                );
                let duration = lerp(cfg.duration_s[0], cfg.duration_s[1], next_unit(&mut self.rng));
                let strike_seed = engine::rng::SplitMix64(self.rng).next_u64();
                let _ = next_unit(&mut self.rng);
                let has_bolt = next_unit(&mut self.rng) < cfg.bolt_chance;
                let bolt_end_y = ground_y + lerp(14.0, 42.0, next_unit(&mut self.rng));

                let mut flash = Lightning::at(pos)
                    .intensity(intensity)
                    .color(flash_col)
                    .spread_rad(cfg.spread_rad)
                    .duration(duration)
                    .light_range(cfg.light_range_m);
                if has_bolt {
                    flash = flash.with_bolt(strike_seed).bolt_end_y(bolt_end_y);
                }
                let sound_pos = if has_bolt {
                    Vec3::new(pos.x, bolt_end_y, pos.z)
                } else {
                    pos
                };
                let dist_m = sound_pos.distance(eye);
                let thunder = (dist_m <= cfg.audible_range_m).then_some(PendingThunder {
                    delay_s: dist_m / cfg.speed_of_sound_mps,
                    position: sound_pos,
                    dist_m,
                    strength: intensity,
                    seed: strike_seed,
                });
                if let Some(t) = thunder {
                    queue_thunder(&mut self.pending_thunder, t);
                }
                strikes.push(LightningStrike {
                    spot_id: Some(spot.id.clone()),
                    flash,
                    thunder,
                });
            }
        }

        // 4. Rare global squall lightning anywhere on Veridia during heavy outdoor rain.
        if local_state.active_spot.is_none() && local_state.outdoor_rain >= cfg.min_rain_global {
            self.global_lightning_s -= dt;
            if self.global_lightning_s <= 0.0 {
                self.global_lightning_s = lerp(
                    cfg.global_interval_s[0],
                    cfg.global_interval_s[1],
                    next_unit(&mut self.rng),
                );
                let dist_xz = lerp(260.0, 880.0, next_unit(&mut self.rng));
                let theta = next_unit(&mut self.rng) * std::f32::consts::TAU;
                let sx = eye.x + theta.cos() * dist_xz;
                let sz = eye.z + theta.sin() * dist_xz;
                let ground_y = ground_y_at(sx, sz);
                let cloud_h = lerp(
                    cfg.cloud_height_m[0],
                    cfg.cloud_height_m[1],
                    next_unit(&mut self.rng),
                );
                let pos = Vec3::new(sx, ground_y + cloud_h, sz);
                let intensity = lerp(1.0, 1.55, next_unit(&mut self.rng));
                let duration = lerp(cfg.duration_s[0], cfg.duration_s[1], next_unit(&mut self.rng));
                let strike_seed = engine::rng::SplitMix64(self.rng).next_u64();
                let _ = next_unit(&mut self.rng);
                let has_bolt = next_unit(&mut self.rng) < cfg.bolt_chance;
                let bolt_end_y = ground_y + lerp(14.0, 42.0, next_unit(&mut self.rng));

                let mut flash = Lightning::at(pos)
                    .intensity(intensity)
                    .color(flash_col)
                    .spread_rad(cfg.spread_rad)
                    .duration(duration)
                    .light_range(cfg.light_range_m);
                if has_bolt {
                    flash = flash.with_bolt(strike_seed).bolt_end_y(bolt_end_y);
                }
                let sound_pos = if has_bolt {
                    Vec3::new(pos.x, bolt_end_y, pos.z)
                } else {
                    pos
                };
                let dist_m = sound_pos.distance(eye);
                let thunder = (dist_m <= cfg.audible_range_m).then_some(PendingThunder {
                    delay_s: dist_m / cfg.speed_of_sound_mps,
                    position: sound_pos,
                    dist_m,
                    strength: intensity,
                    seed: strike_seed,
                });
                if let Some(t) = thunder {
                    queue_thunder(&mut self.pending_thunder, t);
                }
                strikes.push(LightningStrike {
                    spot_id: None,
                    flash,
                    thunder,
                });
            }
        }

        (strikes, due_thunder)
    }

    /// The colour of what a storm blows about at `eye`.
    fn storm_color(&self, continent: &Continent, eye: Vec3) -> Srgb {
        let biome = &continent.map.regions[continent.region_index(eye.x, eye.z)].biome;
        self.file.regions.get(biome).map_or_else(red_earth, |r| r.storm_color)
    }

    /// Per-frame lightweight weather update: updates Engine's `SkyWeather`, wind,
    /// rain-particle shelter gating, indoor broken-window [`RainBreach`] rain strength,
    /// distant/local storm [`Lightning`], delayed [`Stock::Thunder`] audio, camera-centered
    /// Star-Ash drift, and high-altitude Pale Crown shooting stars.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        world: &mut World,
        continent: &Continent,
        world_time_hours: f32,
        eye: Vec3,
        forward: Vec3,
        indoors: bool,
        has_atmosphere: bool,
        fallback_air: f32,
        dt: f32,
    ) -> EngineResult<WeatherTick> {
        let state = self.sample(continent, world_time_hours, eye, indoors);
        let sheltered = state.sheltered;
        self.last_state = state.clone();

        // 1. Drive Engine's PhysicalSky weather, rain particle shelter gating,
        // broken-window RainBreach outdoor storm intensity, and wind.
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
        world.set_rain_breaches_rain(state.outdoor_rain);
        world.set_wind(state.wind)?;

        let fog = if state.under_rock { 0.0 } else { state.sky.fog };
        let storm = self.storm_color(continent, eye);
        self.fog_bank.follow(world, continent, eye, [fog, state.dust], storm, state.wind, dt)?;

        // 2. Storm lightning (local + distant horizon spots) & speed-of-sound delayed thunder.
        let ov_for_spot = self.override_kind;
        let (strikes, due_thunder) = self.step_lightning_and_thunder(
            eye,
            forward,
            &state,
            |x, z| continent.height(x, z),
            |file, spot| {
                evaluate_at(
                    file,
                    world_time_hours,
                    continent,
                    spot.at[0],
                    spot.at[1],
                    ov_for_spot,
                    false,
                )
                .outdoor_rain
            },
            dt,
        );
        let strikes_fired = strikes.len();
        for strike in strikes {
            world.trigger_lightning(state.local_flash(strike.flash))?;
            self.lightning_strikes = self.lightning_strikes.saturating_add(1);
        }
        let thunders_played = due_thunder.len();
        let audible_range_m = self.file.lightning.audible_range_m;
        for t in due_thunder {
            play_thunder(world, &t, audible_range_m, sheltered);
        }
        self.peak_lightning_level = self.peak_lightning_level.max(world.lightning_level());

        // 3. Camera-centered Star-Ash drift emitters (only outdoors on clear Star-Ash nights).
        self.update_star_ash(world, &state, eye, forward)?;

        // 4. One-time subtle atmospheric notice when a Star-Ash night begins.
        let notice = if state.star_ash_intensity > 0.25
            && self.noticed_star_ash_night != Some(state.night_id)
        {
            self.noticed_star_ash_night = Some(state.night_id);
            Some("Fine silver Star-Ash drifts down from the Pale Crown.")
        } else {
            None
        };

        // 5. High-altitude Pale Crown shooting stars.
        self.update_shooting_stars(world, &state, eye, forward, crown_dir, dt)?;

        Ok(WeatherTick {
            state,
            notice,
            active_meteors: self.meteors.len(),
            strikes_fired,
            thunders_played,
        })
    }

    /// Nothing of Solvane's weather falls where a realm beyond the Veil has a
    /// sky of its own.
    pub fn pause(&mut self, world: &mut World) -> EngineResult<()> {
        self.pending_thunder.clear();
        world.set_rain_particles(false);
        world.set_rain_breaches_rain(0.0);
        self.fog_bank.lift(world);
        self.end_star_ash(world)
    }

    fn end_star_ash(&mut self, world: &mut World) -> EngineResult<()> {
        for id in self.star_ash_motes.take().into_iter().chain(self.star_ash_glints.take()) {
            if world.particles_mut().is_running(id) {
                world.particles_mut().stop(id)?;
            }
        }
        self.star_ash_level = 0.0;
        Ok(())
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
            self.end_star_ash(world)?;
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

/// Play one pre-synthesized [`Stock::Thunder`] clip (zero main-thread synthesis cost).
fn play_thunder(world: &mut World, t: &PendingThunder, audible_range_m: f32, sheltered: bool) {
    let variant = if t.dist_m < 350.0 {
        0
    } else if t.dist_m <= 900.0 {
        1
    } else {
        2
    };
    let mut vol = (0.70 + 0.25 * t.strength).clamp(0.65, 1.25);
    if sheltered {
        vol *= 0.55;
    }
    let jitter = (hash_unit(t.seed ^ 0x5448_554E_4445_5201) * 2.0 - 1.0) * 0.08;
    let dist_drop = (t.dist_m / audible_range_m.max(1.0)).clamp(0.0, 1.0) * 0.10;
    let pitch = (1.02 - dist_drop + jitter).clamp(0.82, 1.15);
    world.play_sound(
        &Sound::stock(Stock::Thunder, variant),
        PlaySound::at(t.position)
            .range(250.0, audible_range_m)
            .volume(vol)
            .pitch(pitch)
            .bus(Bus::Ambience)
            .reverb(1.2),
    );
}

// ------------------------------------------------------------ pure helpers

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    engine::ease::ease((x - edge0) / (edge1 - edge0).max(1e-6))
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

fn hash_unit(x: u64) -> f32 {
    engine::rng::SplitMix64(x).unit()
}

fn next_unit(state: &mut u64) -> f32 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    hash_unit(*state)
}

// ------------------------------------------------------------------ unit tests

#[cfg(test)]
mod tests {
    use super::*;
    

    fn load_weather() -> WeatherFile {
        WeatherFile::load(&solvane_base::repo::data().join("world/veridia/weather.json")).unwrap()
    }

    #[test]
    fn weather_file_loads_and_covers_every_veridia_region() {
        let wf = load_weather();
        let map = solvane_areas::world::WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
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

    /// A dry region has its dust storms, which come and go and bring no rain; the coast has none.
    #[test]
    fn dust_blows_over_the_steppe_and_nowhere_near_the_coast() {
        let wf = load_weather();
        let dust = |region: &str, step: u32| {
            let now = evaluate_weather(&wf, step as f32 * 0.25, [(region, 1.0)], None, false);
            (now.dust, now.sky.rain)
        };
        let steppe: Vec<_> = (0..400).map(|s| dust("the_eastern_bloodsteppe", s)).collect();
        let blowing = steppe.iter().filter(|(d, _)| *d > 0.5).count();
        assert!((4..200).contains(&blowing), "{blowing} of 400 quarter hours in a dust storm");
        assert!(steppe.iter().all(|(d, rain)| *d < 0.85 || *rain < 0.2), "it rains in a dust storm");
        assert!((0..400).all(|s| dust("suncoast_downs", s).0 == 0.0));
        // Under the torn sky it is star-ash that blows, and that is green.
        let [r, g, b] = wf.regions["the_veil_scarred_basin"].storm_color.0;
        assert!(g > r && g > b);
        assert_eq!(wf.regions["the_eastern_bloodsteppe"].storm_color, red_earth());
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
            WeatherOverride::from_setting(Some("storm")),
            Ok(Some(WeatherOverride::Storm))
        );
        assert_eq!(
            WeatherOverride::from_setting(Some("STORM")),
            Ok(Some(WeatherOverride::Storm))
        );
        assert_eq!(
            WeatherOverride::from_setting(Some("star_ash")),
            Ok(Some(WeatherOverride::StarAsh))
        );
        assert!(WeatherOverride::from_setting(Some("blizzard")).is_err());
    }

    #[test]
    fn weather_json_validates_spots_and_map_places() {
        let mut wf = load_weather();
        let map = solvane_areas::world::WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
        wf.resolve_places(&map).unwrap();
        let keep = wf
            .spots
            .iter()
            .find(|s| s.id == "duskhollow_keep")
            .expect("duskhollow_keep weather spot present");
        assert_eq!(keep.place.as_deref(), Some("duskhollow_keep"));
        assert!((keep.at[0] - 2150.0).abs() < 1e-3);
        assert!((keep.at[1] - 1850.0).abs() < 1e-3);
        assert!((keep.radius_m - 250.0).abs() < 1e-3);
        assert!((keep.fade_m - 180.0).abs() < 1e-3);
    }

    #[test]
    fn weather_spot_radial_fade_is_smooth_and_isolates_fen() {
        let wf = load_weather();

        let center = [2150.0f32, 1850.0f32];
        let t = 23.0f32;
        let fen_base = evaluate_weather(&wf, t, [("duskhollow_fen", 1.0)], None, false);

        let mut prev = evaluate_weather_at(
            &wf,
            t,
            [("duskhollow_fen", 1.0)],
            Some(center),
            None,
            false,
        );
        assert_eq!(prev.active_spot.as_deref(), Some("duskhollow_keep"));
        assert!(prev.sky.rain >= 0.72);

        for step in 1..=50 {
            let d = step as f32 * 10.0;
            let pos = [center[0] + d, center[1]];
            let cur =
                evaluate_weather_at(&wf, t, [("duskhollow_fen", 1.0)], Some(pos), None, false);
            assert!(
                (cur.sky.rain - prev.sky.rain).abs() < 0.06,
                "abrupt rain jump at d={d} m: {} -> {}",
                prev.sky.rain,
                cur.sky.rain
            );
            assert!(
                (cur.wind - prev.wind).abs() < 0.12,
                "abrupt wind jump at d={d} m: {} -> {}",
                prev.wind,
                cur.wind
            );
            assert!(
                (cur.sky.cover - prev.sky.cover).abs() < 0.05,
                "abrupt cover jump at d={d} m: {} -> {}",
                prev.sky.cover,
                cur.sky.cover
            );
            if d >= 430.0 {
                assert_eq!(
                    cur, fen_base,
                    "beyond radius_m + fade_m (d={d} m), duskhollow_fen must be bit-for-bit untouched"
                );
            }
            prev = cur;
        }
    }

    #[test]
    fn duskhollow_keep_is_stormy_at_night_and_milder_by_day() {
        let wf = load_weather();
        let keep_at = [2150.0f32, 1850.0f32];

        let mut night_sum = 0.0f32;
        let mut night_n = 0u32;
        let mut night_min = f32::INFINITY;
        let mut night_max = 0.0f32;
        let mut day_sum = 0.0f32;
        let mut day_n = 0u32;
        let mut fen_night_sum = 0.0f32;

        for i in 0..96 {
            let t = i as f32 * 0.25; // full 24h in 15-min steps
            let keep = evaluate_weather_at(
                &wf,
                t,
                [("duskhollow_fen", 1.0)],
                Some(keep_at),
                None,
                false,
            );
            let fen = evaluate_weather(&wf, t, [("duskhollow_fen", 1.0)], None, false);
            if keep.night_weight > 0.95 {
                assert!(
                    keep.sky.rain >= 0.72,
                    "night keep rain fell below floor at t={t}: {}",
                    keep.sky.rain
                );
                night_min = night_min.min(keep.sky.rain);
                night_max = night_max.max(keep.sky.rain);
                night_sum += keep.sky.rain;
                fen_night_sum += fen.sky.rain;
                night_n += 1;
            } else if keep.daylight > 0.95 {
                day_sum += keep.sky.rain;
                day_n += 1;
            }
        }
        assert!(night_n > 10 && day_n > 10);
        let night_mean = night_sum / night_n as f32;
        let day_mean = day_sum / day_n as f32;
        let fen_night_mean = fen_night_sum / night_n as f32;

        assert!(
            night_max - night_min > 0.04,
            "night storm should swell organically rather than hold a flat line: min={night_min:.3}, max={night_max:.3}"
        );
        assert!(
            night_mean > day_mean * 2.5,
            "keep night mean ({night_mean:.3}) should be much wetter than daytime keep ({day_mean:.3})"
        );
        assert!(
            night_mean > fen_night_mean * 2.5,
            "keep night mean ({night_mean:.3}) should be much wetter than fen baseline ({fen_night_mean:.3})"
        );
    }

    #[test]
    fn distant_keep_lightning_queues_speed_of_sound_thunder() {
        let wf = load_weather();

        let mut sys = WeatherSystem::new(wf.clone(), None);
        // Observer stands 686 m west of Duskhollow Keep in Duskhollow Fen (outside 430 m rain fade).
        let eye = Vec3::new(2150.0 - 686.0, 20.0, 1850.0);
        let forward = Vec3::X;
        let local = evaluate_weather_at(
            &wf,
            23.0,
            [("duskhollow_fen", 1.0)],
            Some([eye.x, eye.z]),
            None,
            false,
        );
        assert!(
            local.active_spot.is_none(),
            "observer at 686 m must be outside keep rain fade"
        );

        let mut got_strike = None;
        for _ in 0..300 {
            let (strikes, _) = sys.step_lightning_and_thunder(
                eye,
                forward,
                &local,
                |_, _| 18.0,
                |file, spot| {
                    evaluate_weather_at(
                        file,
                        23.0,
                        [("duskhollow_fen", 1.0)],
                        Some(spot.at),
                        None,
                        false,
                    )
                    .outdoor_rain
                },
                0.1,
            );
            if let Some(s) = strikes.into_iter().next() {
                got_strike = Some(s);
                break;
            }
        }
        let strike = got_strike.expect("distant keep storm should fire lightning at night");
        assert_eq!(strike.spot_id.as_deref(), Some("duskhollow_keep"));
        assert!(strike.flash.validate().is_ok());

        let thunder = strike
            .thunder
            .expect("strike at ~686 m must queue speed-of-sound thunder");
        assert!(!sys.pending_thunder().is_empty());
        let expected_delay = thunder.dist_m / wf.lightning.speed_of_sound_mps;
        assert!(
            (thunder.delay_s - expected_delay).abs() < 1e-4,
            "delay {} != dist/c {}",
            thunder.delay_s,
            expected_delay
        );
        // At 686 m from storm center (±180 m disk, ~300 m cloud), delay lands around ~2.0 s.
        assert!(
            (1.3..=3.1).contains(&thunder.delay_s),
            "expected ~2 s thunder delay from 686 m, got {:.2} s (dist={:.1} m)",
            thunder.delay_s,
            thunder.dist_m
        );

        // Advance time past delay_s and verify the queued thunder arrives.
        let mut played = 0usize;
        let steps = ((thunder.delay_s / 0.1).ceil() as usize) + 2;
        for _ in 0..steps {
            let (_, due) = sys.step_lightning_and_thunder(
                eye,
                forward,
                &local,
                |_, _| 18.0,
                |_, _| 0.0, // suppress new strikes while draining
                0.1,
            );
            played += due.len();
        }
        assert_eq!(played, 1, "queued thunder should arrive after delay_s");
    }

    #[test]
    #[ignore = "slow: builds Veridia and the actual Underways"]
    fn the_underways_stay_sheltered_across_the_camera_probe_limit() {
        let area = crate::land::game_area().unwrap();
        let c = crate::land::game_continent(solvane_base::repo::data(), area, 8.).unwrap();
        let weather = WeatherSystem::new(load_weather(), None);
        let w = c.dungeons.iter().find(|w| w.id() == "underways").unwrap();
        let mut crossings = 0;
        for piece in &w.file().pieces {
            let solvane_areas::dungeon::PieceKind::Chamber { at, size, .. } = &piece.kind else {
                continue;
            };
            if size[1] < 12. {
                continue;
            }
            let mut last = None;
            for step in -18..=18 {
                let from = Vec3::from_array(*at) + Vec3::X * (size[0] * step as f32 / 20.);
                let eye = from + Vec3::Y * 1.7;
                if w.open(eye.to_array()) <= 0. {
                    last = None;
                    continue;
                }
                // Sample the short probe against the authored void without
                // needing to stream the collision mesh or open a window.
                let near = (0..=36).any(|i| {
                    w.open((from + Vec3::Y * (2.15 + i as f32 * 0.25)).to_array()) <= 0.
                });
                let wx = weather.sample(&c, 0., eye, near);
                assert!(wx.under_rock, "{} {eye:?}", piece.id);
                assert_eq!(wx.grade_cover(1., near, 1. / 60.), 1.);
                if last.is_some_and(|was| was != near) {
                    crossings += 1;
                }
                last = Some(near);
            }
        }
        assert!(crossings > 0);
        eprintln!("{crossings} changes in ceiling reach");
    }

    #[test]
    #[ignore = "slow: builds Veridia"]
    fn weather_stops_under_the_suncoast_vault_and_resumes_in_the_open() {
        let area = crate::land::game_area().unwrap();
        let c = crate::land::game_continent(solvane_base::repo::data(), area, 8.).unwrap();
        let mut weather = WeatherSystem::new(load_weather(), None);
        let ground = |x, z| Vec3::new(x, c.height(x, z) + 1.7, z);
        let eye = ground(-618., 1707.);
        let (rock, rise) = c.rock_at(eye.x, eye.z).unwrap();
        let base = c.height(eye.x, eye.z) - rise;
        let ceiling = rock
            .spans()
            .iter()
            .map(|s| base + s[0])
            .fold(f32::MAX, f32::min);
        assert!(ceiling > eye.y + 9.);
        let above = Vec3::new(eye.x, base + rock.top() + 1., eye.z);
        for kind in [
            WeatherOverride::Rain,
            WeatherOverride::Squall,
            WeatherOverride::Storm,
        ] {
            weather.set_override(Some(kind));
            let inside = weather.sample(&c, 12., eye, false);
            assert!(inside.sheltered && inside.under_rock && inside.outdoor_rain > 0.);
            assert_eq!((inside.sky.rain, inside.sky.fog, inside.wind), (0., 0., 0.));
            for open in [above, ground(-693., 1675.), ground(-528., 1714.)] {
                let outside = weather.sample(&c, 12., open, false);
                assert!(
                    !outside.sheltered && outside.sky.rain > 0. && outside.wind > 0.,
                    "{open:?}"
                );
            }
        }
        let cave = weather.sample(&c, 12., eye, false);
        let hill = weather.sample(&c, 12., above, false);
        let (strikes, _) = weather.step_lightning_and_thunder(
            eye,
            Vec3::Z,
            &cave,
            |x, z| c.height(x, z),
            |_, _| 0.,
            1.,
        );
        let flash = strikes.first().expect("forced storm").flash;
        assert_eq!(cave.local_flash(flash).light_range_m, 0.);
        assert!(hill.local_flash(flash).light_range_m > 0.);
        weather.set_override(Some(WeatherOverride::StarAsh));
        assert_eq!(weather.sample(&c, 0., eye, false).star_ash_intensity, 0.);
        assert!(weather.sample(&c, 0., above, false).star_ash_intensity > 0.);
    }

    #[test]
    fn sheltered_keep_interior_keeps_outdoor_rain_for_window_breaches() {
        let wf = load_weather();

        let sheltered = evaluate_weather_at(
            &wf,
            23.0,
            [("duskhollow_fen", 1.0)],
            Some([2150.0, 1850.0]),
            None,
            true,
        );
        assert_eq!(sheltered.active_spot.as_deref(), Some("duskhollow_keep"));
        assert_eq!(sheltered.sky.rain, 0.0);
        assert!(
            sheltered.outdoor_rain >= 0.72,
            "outdoor_rain must stay >= 0.72 for RainBreach openings while sheltered, got {}",
            sheltered.outdoor_rain
        );
        assert_eq!(sheltered.star_ash_intensity, 0.0);
        assert_eq!(sheltered.sky_weather(true, 0.0).rain, 0.0);
    }
}
