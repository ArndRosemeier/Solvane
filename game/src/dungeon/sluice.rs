//! #380 headless experiment. The Keep's crypt concept has two high aisles,
//! a sarcophagus splitting the surge, and a lower crossing before the vault.
//! Prove the water envelope before installing any lever or changing host saves.
//! No world tick, regional water window or renderer is involved.

use engine::glam::{Vec2, Vec3};
use engine::water::{SourceId, Water, WaterRegion, WaterSource, WaterTerrain};
use solvane_areas::dungeon::Warren;
use std::time::{Duration, Instant};

const HZ: u16 = 20;
const DT: f32 = 1. / HZ as f32;
const CHARGE: f32 = 16.; // m³ held in the upstream tank
const FEED: u16 = 2 * HZ;
const DRAIN: u16 = 8 * HZ;
const RELIEF: u16 = 16 * HZ;
const END: u16 = 36 * HZ;

// The authoritative side only needs a fixed clock, never the client's water cells.
// A real reward remains the same #377 cache ID on every cycle.
mod control {
    use super::{DRAIN, END, FEED, RELIEF};
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Eq, Clone, Copy)]
    pub(super) enum Valve {
        Feed,
        Shut,
        Drain,
        Relief,
    }

    /// Mutate only via Cycle::pull and Cycle::advance.
    #[derive(Debug, PartialEq, Eq, Clone, Copy, Serialize, Deserialize, Default)]
    pub(super) struct Cycle {
        releases: u32,
        tick: u16,
        blocked: bool,
    }

    impl Cycle {
        pub(super) fn pull(&mut self, blocked: bool) -> bool {
            if self.active() {
                return false;
            }
            self.releases += 1;
            self.tick = 0;
            self.blocked = blocked;
            true
        }

        pub(super) fn active(self) -> bool {
            self.releases > 0 && self.tick < END
        }

        pub(super) fn revealed(self) -> bool {
            self.releases > 1 || self.tick == END
        }

        pub(super) fn tick(self) -> u16 {
            self.tick
        }

        pub(super) fn advance(&mut self) -> Option<Valve> {
            if !self.active() {
                return None;
            }
            let t = self.tick;
            self.tick += 1;
            Some(if t < FEED {
                Valve::Feed
            } else if t < DRAIN {
                Valve::Shut
            } else if !self.blocked {
                Valve::Drain
            } else if t >= RELIEF {
                Valve::Relief
            } else {
                Valve::Shut
            })
        }
    }
}

use control::{Cycle, Valve};

#[test]
fn the_sluice_ignores_repeat_pulls_and_remembers_the_reveal() {
    for blocked in [false, true] {
        let mut host = Cycle::default();
        assert_eq!(host.advance(), None);
        assert!(host.pull(blocked));
        let mut charged = 0;
        for t in 0..END {
            assert!(!host.pull(!blocked));
            assert!(!host.revealed());
            if t == HZ || t == DRAIN || t == RELIEF {
                let wire = serde_json::to_string(&host).unwrap();
                let mut guest: Cycle = serde_json::from_str(&wire).unwrap();
                assert_eq!(guest, host);
                while guest.active() {
                    guest.advance();
                }
                assert!(guest.revealed());
                host = serde_json::from_str(&wire).unwrap();
            }
            let action = host.advance().unwrap();
            charged += u16::from(action == Valve::Feed);
            if t == DRAIN {
                assert_eq!(action, if blocked { Valve::Shut } else { Valve::Drain });
            }
            if t == RELIEF && blocked {
                assert_eq!(action, Valve::Relief);
            }
        }
        assert_eq!(charged, FEED);
        assert_eq!(host.advance(), None);
        assert!(host.revealed());
        assert!(host.pull(false));
        assert!(host.revealed());
    }
    // The prototype stays confined to tests. Gameplay has no second lever path.
    assert!(include_str!("../dungeon.rs")
        .replace("\r\n", "\n")
        .contains("#[cfg(test)]\nmod sluice;"));
}

struct Crypt(Warren);

impl Crypt {
    fn new() -> Self {
        let file = serde_json::from_value(serde_json::json!({
            "id": "test_sluice", "name": "Ossuary section", "place": "duskhollow_keep", "seed": 380,
            "site": {
                "gorge": {"from":[-80,30,0], "to":[-60,30,0], "width_m":[10,20], "wall_steep":2.5},
                "yard": {"at":[-60,30,0], "radius_m":15, "wall_steep":2.5}
            },
            "pieces": [
                {"id":"crypt", "kind":"tunnel", "points":[[-2,1.6,0],[16,-0.56,0]], "width_m":16, "height_m":7},
                {"id":"upper", "kind":"tunnel", "points":[[-2,12,0],[16,12,0]], "width_m":16, "height_m":6}
            ]
        })).unwrap();
        Self(Warren::new(file).unwrap())
    }

    fn high(x: f32, z: f32) -> bool {
        !(0. ..14.).contains(&x) || z.abs() >= 3.
    }
}

impl WaterTerrain for Crypt {
    fn density(&self, p: Vec3) -> f32 {
        let rock = self.0.carve(p.to_array(), 30. - p.y);
        let tomb = (4. ..6.).contains(&p.x) && p.z.abs() < 1.;
        if tomb || Self::high(p.x, p.z) {
            rock.max(2.75 - p.y)
        } else {
            rock
        }
    }
}

/// Mutate only via Section::step. An unoccupied site can drop this whole object.
struct Section {
    water: Water,
    valve: Valve,
    ports: Vec<SourceId>,
}

impl Section {
    fn new() -> Self {
        let crypt = Crypt::new();
        // Confirm three distinct spaces in the same column.
        for (height, solid) in [
            (-2., true),
            (2., false),
            (9., true),
            (14., false),
            (24., true),
            (31., false),
        ] {
            assert_eq!(crypt.density(Vec3::new(10., height, 0.)) > 0., solid);
        }
        let region = WaterRegion::new(Vec2::new(-2., -5.), Vec2::new(16., 5.), 0.5, -3., 32.);
        Self {
            water: Water::new(region, &crypt),
            valve: Valve::Shut,
            ports: vec![],
        }
    }

    fn step(&mut self, state: &mut Cycle) {
        let Some(next) = state.advance() else { return };
        if next != self.valve {
            for id in self.ports.drain(..) {
                self.water.remove_source(id);
            }
            self.valve = next;
            // Each port sits at the centre of one 50 cm column in the lower span.
            let (x, count, rate) = match next {
                Valve::Feed => (1.25, 8, CHARGE / (FEED as f32 * DT)),
                Valve::Shut => (0., 0, 0.),
                Valve::Drain => (13.75, 12, -6.),
                Valve::Relief => (13.25, 12, -6.),
            };
            for i in 0..count {
                let z = (i as f32 + 0.5 - count as f32 * 0.5) * 0.5;
                self.ports.push(self.water.add_source(WaterSource {
                    position: Vec3::new(x, 2., z),
                    rate: rate / count as f32,
                }));
            }
        }
        self.water.update(DT);
        assert!((self.water.stats().simulated_seconds - DT).abs() < 1e-5);
    }
}

#[test]
#[ignore = "slow: solve and probe two full layered Ossuary floods"]
fn surge_parts_around_the_tomb_and_recedes_even_with_a_blocked_grate() {
    let mut section = Section::new();
    let mut state = Cycle::default();
    for blocked in [false, true] {
        assert!(state.pull(blocked));
        let before = section.water.total_volume();
        let mut cost = Duration::ZERO;
        let mut peaks = [0f32; 2];
        let mut high = 0f32;
        let mut last_wet = 0;
        while state.active() {
            let start = Instant::now();
            section.step(&mut state);
            cost += start.elapsed();
            let water = &section.water;
            let tick = state.tick();
            let volume = water.total_volume();
            assert!(
                volume <= before + CHARGE as f64 + 0.002,
                "overdraw at {tick}: {volume}"
            );
            if tick == if blocked { RELIEF } else { DRAIN } {
                assert!(
                    (volume - before - CHARGE as f64).abs() < 0.002,
                    "lost charge: {volume}"
                );
            }
            let region = water.region();
            for z in 0..region.cells_z {
                for x in 0..region.cells_x {
                    let p = region.column_centre(x, z);
                    let at = |y| Vec3::new(p.x, y, p.y);
                    assert!(
                        water.sample(at(14.)).is_none() && water.sample(at(31.)).is_none(),
                        "leak above {p:?}"
                    );
                    if Crypt::high(p.x, p.y) {
                        assert!(water.sample(at(3.)).is_none(), "flooded dry path at {p:?}");
                    }
                }
            }
            for (peak, z) in peaks.iter_mut().zip([-1.75, 1.75]) {
                if let Some(s) = water.sample(Vec3::new(5.25, 2., z)) {
                    *peak = peak.max(s.current.x);
                }
            }
            let crossing = (-5..=4)
                .map(|i| {
                    water
                        .sample(Vec3::new(11.25, 2., (i as f32 + 0.5) * 0.5))
                        .map_or(0., |s| s.water_depth)
                })
                .fold(0., f32::max);
            high = high.max(crossing);
            if crossing > 0.10 {
                last_wet = tick;
            }
        }
        let left = section.water.total_volume();
        println!("blocked={blocked} currents={peaks:?} m/s crossing peak={high:.3} m last >10 cm at {:.2} s remaining={left:.3} m³ mean step={:?}",last_wet as f32 * DT,cost/END as u32);
        assert!(peaks.iter().all(|v| *v > 0.2));
        assert!(high > 0.20 && last_wet < END - HZ);
        assert!(left < CHARGE as f64 * 0.10);
        let asleep = section.water.time();
        section.step(&mut state);
        assert_eq!(section.water.time(), asleep);
    }
}
