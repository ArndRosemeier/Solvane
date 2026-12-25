//! The night the two moons stand together. The sky says when: a moon lags
//! behind the sun by its phase (Engine's `MoonSpec`), so two of the same
//! phase stand side by side, and `data/looks/light.json` holds the paths of
//! both. No deck card brings it, and it takes the place of the day's card.
use super::Riches;
use crate::load::{err, LoadError};
use serde::Deserialize;
use solvane_base::ease::smoothstep;
use std::f64::consts::TAU;

/// When on its day a night is looked at: its middle, in days.
const NIGHT_AT: f64 = 0.96;

/// How a moon goes round, as `light.json` has it (its look is not read here).
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct MoonPath {
    period_days: f64,
    phase: f64,
}

/// The part of `light.json` the calendar needs.
#[derive(Deserialize)]
pub(crate) struct SkyFile {
    pub moons: Vec<MoonPath>,
}

impl MoonPath {
    /// 0 new, 0.5 full, in the night of `day`.
    fn phase_on(&self, day: f64) -> f64 {
        ((day + NIGHT_AT) / self.period_days + self.phase).rem_euclid(1.0)
    }

    /// Lit share of its disc, 0..1.
    fn lit_on(&self, day: f64) -> f64 {
        (1.0 - (self.phase_on(day) * TAU).cos()) * 0.5
    }
}

/// What a night of both moons brings.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoonNightDef {
    /// Both discs are lit by at least this share, or nothing opens.
    pub lit: f64,
    /// How far from a player the glade is, metres.
    pub from_m: [f32; 2],
    pub radius_m: f32,
    /// How many flowers stand in it.
    pub flowers: u32,
    /// How long the flowers take to open, and to close at dawn, seconds.
    pub opens_s: f64,
    /// How much brighter the wonders shine: 1 is as ever.
    pub wonders: f32,
    /// What the great flower in the middle leaves.
    pub petals: Riches,
}

impl MoonNightDef {
    /// How far the flowers are open, 0..1, on an evening from `starts_s` to `ends_s`.
    pub fn open(&self, starts_s: f64, ends_s: f64, clock_s: f64) -> f32 {
        smoothstep(
            0.0,
            1.0,
            ((clock_s - starts_s).min(ends_s - clock_s) / self.opens_s) as f32,
        )
    }

    pub(super) fn validate(&self, moons: &[MoonPath]) -> Result<(), LoadError> {
        let rising = 0.0 < self.from_m[0] && self.from_m[0] <= self.from_m[1];
        if !(rising
            && self.radius_m > 2.0
            && (5..=400).contains(&self.flowers)
            && self.opens_s > 1.0)
        {
            return err("events.json moons: the glade needs a distance, a size, 5 to 400 flowers and time to open");
        }
        if !((0.0..1.0).contains(&self.lit) && (1.0..=3.0).contains(&self.wonders)) {
            return err(
                "events.json moons: `lit` is a share, and the wonders shine 1 to 3 times as bright",
            );
        }
        if moons.len() != 2 || moons.iter().any(|m| m.period_days <= 0.0) {
            return err("light.json: the calendar knows a night of two moons, with a period each");
        }
        Ok(())
    }

    /// Whether the moons stand together in the night of `day`: nearer than
    /// in the nights before and after, and bright.
    pub(super) fn meet(&self, moons: &[MoonPath], day: u64) -> bool {
        let [a, b] = moons else {
            return false;
        };
        let apart = |d: f64| {
            let gap = (a.phase_on(d) - b.phase_on(d)).rem_euclid(1.0);
            gap.min(1.0 - gap)
        };
        let d = day as f64;
        apart(d) < apart(d - 1.0)
            && apart(d) <= apart(d + 1.0)
            && a.lit_on(d).min(b.lit_on(d)) >= self.lit
    }
}
