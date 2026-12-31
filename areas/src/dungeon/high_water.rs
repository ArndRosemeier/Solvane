//! High water (docs/dungeons/high_water.md): from time to time some pools of a place rise over
//! their banks and fall again. What stands in the files, the walks, the litter and the ways
//! through the place are made for low water; only what swims, wades or wakes asks for the
//! water of this moment ([`Warren::water_beside`], [`Warren::flooded_at`]).
use super::flood::{self, Flood};
use super::{HazardPhase, Pool, Warren, WarrenError, WarrenFile};
use serde::Deserialize;
use solvane_base::ease::smoothstep;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// The shortest warning, and the least of the time in which the water is low.
const WARNS_S: f32 = 4.;
const LOW: f32 = 0.55;
/// Water that has risen less than this counts as low (m).
const STILL_M: f32 = 0.01;

#[derive(Clone, Debug, Deserialize, PartialEq, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct HighWater {
    /// The pools of this file that rise, by their ids. Their `level` is low water.
    pub pools: Vec<String>,
    /// How far they rise (m).
    pub up_m: f32,
    /// From one high water to the next (s), and how long one lasts with its rise and its fall.
    pub every_s: f32,
    pub lasts_s: f32,
    /// How long the water takes to rise, and again to fall (s).
    pub turns_s: f32,
    /// For how long it is announced (s).
    pub warns_s: f32,
    /// The wings whose visitors are told, by name, and what they are told.
    pub wings: Vec<String>,
    pub says: String,
    pub over: String,
}

impl HighWater {
    /// The same for the host and for every guest: it hangs on the host's clock alone.
    pub fn phase(&self, host_time_s: f32) -> HazardPhase {
        HazardPhase::at(host_time_s, self.every_s, self.warns_s / self.every_s, self.lasts_s / self.every_s)
    }

    /// How far the water stands over low water at that moment (m).
    pub fn up(&self, host_time_s: f32) -> f32 {
        match self.phase(host_time_s) {
            HazardPhase::Active(p) => {
                let s = p * self.lasts_s;
                self.up_m * smoothstep(0., self.turns_s, s.min(self.lasts_s - s))
            }
            _ => 0.,
        }
    }

    pub(super) fn check(&self, file: &WarrenFile) -> Result<(), WarrenError> {
        let wrong = |why: String| Err(WarrenError(format!("{}: high_water {why}", file.id)));
        let numbers = [self.up_m, self.every_s, self.lasts_s, self.turns_s, self.warns_s];
        if numbers.iter().any(|t| !t.is_finite() || *t <= 0.) || self.warns_s < WARNS_S {
            return wrong(format!("needs numbers above 0, and a warning of {WARNS_S} s"));
        }
        if 2. * self.turns_s >= self.lasts_s {
            return wrong("falls before it has risen".into());
        }
        if self.lasts_s + self.warns_s > self.every_s * (1. - LOW) {
            return wrong(format!("leaves less than {} % of the time low", LOW * 100.));
        }
        if let Some(p) = self.pools.iter().find(|p| file.pools.iter().all(|f| f.id != **p)) {
            return wrong(format!("names no pool of the place: {p}"));
        }
        if let Some(w) = self.wings.iter().find(|w| file.wings.iter().all(|f| f.name != **w)) {
            return wrong(format!("names no wing of the place: {w}"));
        }
        if self.pools.is_empty() || self.wings.is_empty() || self.says.trim().is_empty() || self.over.trim().is_empty() {
            return wrong("needs pools, wings, `says` and `over`".into());
        }
        Ok(())
    }
}

/// The pools that rise, filled to high water, and how far they have risen now.
#[derive(Debug, Default)]
pub(super) struct Risen {
    now: AtomicU32,
    /// The pool's number in the file, the pool at high water, and that water.
    pools: Vec<(usize, Pool, flood::Water)>,
}

impl Clone for Risen {
    fn clone(&self) -> Self {
        Self { now: AtomicU32::new(self.now.load(Relaxed)), pools: self.pools.clone() }
    }
}

impl engine_shelf::Keep for Risen {
    fn put(&self, out: &mut engine_shelf::Out) {
        self.pools.put(out);
    }
    fn take(from: &mut engine_shelf::In<'_>) -> Result<Self, engine_shelf::Damaged> {
        Ok(Self { now: AtomicU32::new(0), pools: engine_shelf::Keep::take(from)? })
    }
}

impl Risen {
    pub(super) fn of(file: &WarrenFile) -> Self {
        let Some(h) = &file.high_water else { return Self::default() };
        let pools = (file.pools.iter().enumerate())
            .filter(|(_, p)| h.pools.contains(&p.id))
            .map(|(i, p)| (i, Pool { level: p.level + h.up_m, ..p.clone() }, flood::Water::default()));
        Self { now: AtomicU32::new(0), pools: pools.collect() }
    }

    fn up(&self) -> f32 {
        f32::from_bits(self.now.load(Relaxed))
    }
}

impl Warren {
    pub fn high_water(&self) -> Option<&HighWater> {
        self.file.high_water.as_ref()
    }

    /// Brings the water to where it stands at that moment. The host does so every tick, a guest
    /// every frame.
    pub fn set_water_clock(&self, host_time_s: f32) {
        if let Some(h) = self.high_water() {
            self.risen.now.store(h.up(host_time_s).to_bits(), Relaxed);
        }
    }

    /// The pools that rise: each one's number in the file and its water at high water.
    pub fn high_floods(&self) -> impl Iterator<Item = (usize, &Flood)> {
        self.risen.pools.iter().map(|(i, pool, water)| (*i, water.flood(self, pool)))
    }

    /// The surface at (x, z) as it stands at this moment.
    pub(super) fn water_now(&self, x: f32, z: f32) -> Option<f32> {
        let up = self.risen.up();
        if up > STILL_M {
            if let Some((i, ..)) = self.risen.pools.iter().find(|(_, pool, water)| water.wet_at(self, pool, x, z)) {
                return Some(self.file.pools[*i].level + up);
            }
        }
        self.water_level(x, z)
    }

    /// Whether high water stands over these feet now, more than ankle-deep.
    pub fn flooded_at(&self, [x, y, z]: [f32; 3]) -> bool {
        const ANKLE_M: f32 = 0.25;
        let level = self.water_now(x, z).filter(|_| self.risen.up() > STILL_M);
        level.is_some_and(|l| (ANKLE_M..4.).contains(&(l - y)))
    }

    /// Whether whoever stands there is told of high water.
    pub fn hears_high_water(&self, [x, y, z]: [f32; 3]) -> bool {
        let Some(h) = self.high_water() else { return false };
        self.wing_index([x, y + 1., z]).is_some_and(|i| h.wings.contains(&self.file.wings[i].name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hall with a channel in the middle: at high water it stands over the hall's floor too.
    fn hall() -> Result<Warren, String> {
        let file = serde_json::json!({
            "id": "quay", "name": "Quay", "place": "nowhere", "seed": 1, "note": "",
            "site": {"yard": {"at": [0, 40, 60], "radius_m": 2, "wall_steep": 2}, "gorge": {"from": [0, 40, 56], "to": [0, 40, 60], "width_m": [3, 3], "wall_steep": 2}},
            "build": {"room": {"plan": "box", "roof": "flat"}},
            "wings": [{"name": "Quay", "levels": [1, 2], "pieces": ["street", "bed"]}],
            "pieces": [
                {"id": "street", "kind": "chamber", "at": [0, 0, 0], "size": [14, 8, 14], "pillars": []},
                {"id": "bed", "kind": "chamber", "at": [0, -6, 0], "size": [5, 12, 14], "pillars": []}
            ],
            "pools": [{"id": "canal", "at": [0, 0], "radius_m": 14, "level": -1}],
            "high_water": {"pools": ["canal"], "up_m": 2, "every_s": 100, "lasts_s": 30, "turns_s": 10, "warns_s": 6,
                "wings": ["Quay"], "says": "a", "over": "b"}
        });
        let file: WarrenFile = serde_json::from_value(file).map_err(|e| e.to_string())?;
        Warren::new(file).map_err(|e| e.0)
    }

    #[test]
    fn the_water_comes_over_the_quay_and_goes_again() {
        let w = hall().unwrap();
        let (quay, middle) = ([10., 0., 0.], [0., -6., 0.]);
        let at = |t: f32| {
            w.set_water_clock(t);
            (w.water_beside(middle[0], middle[2]), w.flooded_at(quay))
        };
        assert_eq!(at(20.), (Some(-1.), false));
        assert_eq!(at(68.), (Some(-1.), false), "it is announced before it moves");
        assert_eq!(at(85.), (Some(1.), true));
        assert!(w.water_beside(10., 0.).is_some_and(|l| (l - 1.).abs() < 0.01));
        let falling = at(95.).0.unwrap();
        assert!(falling > -1. && falling < 1.);
        assert_eq!(at(101.), (Some(-1.), false));
        assert_eq!(w.water_level(10., 0.), None, "what is planned is planned for low water");
        let h = w.high_water().unwrap();
        assert!((0..1000).all(|i| (h.up(i as f32 * 0.1) - h.up((i + 1) as f32 * 0.1)).abs() < 0.04), "it never jumps");
        assert!(HighWater { lasts_s: 60., ..h.clone() }.check(&w.file).is_err());
        assert!(HighWater { pools: vec!["sea".into()], ..h.clone() }.check(&w.file).is_err());
    }
}
