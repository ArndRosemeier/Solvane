//! The headless Ossuary section exercises the same clock as a live world.
//! The disposable water solver stays confined to tests.

use engine::glam::Vec3;
use engine::water::{Water, WaterTerrain};
use solvane_areas::dungeon::Warren;
use solvane_rules::sluice::{Cycle, Valve, CHARGE, DRAIN, DT, END, FEED, HZ, RELIEF};
use std::time::{Duration, Instant};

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

mod projection;
use projection::Projection;

#[test]
#[ignore = "slow: solve and probe two full layered Ossuary floods"]
fn surge_parts_around_the_tomb_and_recedes_even_with_a_blocked_grate() {
    let mut section = Projection::default();
    let mut state = Cycle::default();
    for blocked in [false, true] {
        assert!(state.pull(blocked));
        assert!(section.water().is_none());
        let mut cost = Duration::ZERO;
        let mut peaks = [0f32; 2];
        let mut high = 0f32;
        let mut last_wet = 0;
        let mut left = 0.;
        let mut worked = 0;
        while state.active() {
            state.advance();
            let start = Instant::now();
            worked += section.follow(state, 1);
            cost += start.elapsed();
            if !state.active() {
                break;
            }
            let water = section.water().unwrap();
            let tick = state.tick();
            let volume = water.total_volume();
            left = volume;
            assert!(
                volume <= CHARGE as f64 + 0.002,
                "overdraw at {tick}: {volume}"
            );
            if tick == if blocked { RELIEF } else { DRAIN } {
                assert!(
                    (volume - CHARGE as f64).abs() < 0.002,
                    "lost charge: {volume}"
                );
            }
            assert_dry_routes(water);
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
        assert_eq!(worked, END - 1);
        println!("blocked={blocked} currents={peaks:?} m/s crossing peak={high:.3} m last >10 cm at {:.2} s remaining={left:.3} m³ mean step={:?}",last_wet as f32 * DT,cost/worked as u32);
        assert!(peaks.iter().all(|v| *v > 0.2));
        assert!(high > 0.20 && last_wet < END - HZ);
        assert!(left < CHARGE as f64 * 0.10);
        assert!(section.water().is_none());
        assert_eq!(section.follow(state, END), 0);
    }
}

fn assert_dry_routes(water: &Water) {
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
}

#[test]
fn a_stale_packet_cannot_restart_a_dry_or_revealed_site() {
    let mut clock = Cycle::default();
    let mut view = Projection::default();
    assert!(clock.pull(false));
    clock.advance();
    let stale = clock;
    clock.advance();
    assert_eq!(view.follow(clock, 0), 0);
    // The target has advanced even though the replay cursor has not.
    assert_eq!(view.follow(stale, END), 0);
    let mut conflict = Cycle::default();
    assert!(conflict.pull(true));
    while conflict.tick() <= clock.tick() {
        conflict.advance();
    }
    assert_eq!(view.follow(conflict, END), 0);
    assert!(view.water().is_none());
    while clock.active() {
        clock.advance();
    }
    // A distant client that missed every live tick still sees the discovery.
    assert!(clock.revealed());
    assert_eq!(view.follow(clock, END), 0);
    assert_eq!(view.follow(stale, END), 0);
    assert!(view.water().is_none());
    assert!(clock.pull(true));
    assert_eq!(view.follow(clock, END), 0);
    assert_eq!(view.follow(stale, END), 0);
    assert!(view.water().is_none());
    assert!(clock.revealed());
}

#[test]
fn the_disposable_solver_uses_the_rules_clock_only_in_tests() {
    assert!(include_str!("../dungeon.rs")
        .replace("\r\n", "\n")
        .contains("#[cfg(test)]\nmod sluice;"));
    let projection = include_str!("sluice/projection.rs");
    assert!(projection.contains(".accept(target)") && projection.contains(".advance()"));
    for primitive in ["struct Cycle", ".blocked", ".releases", "const END:"] {
        assert!(!projection.contains(primitive));
    }
}

fn checkpoint(state: Cycle) -> Cycle {
    let wire = serde_json::to_string(&state).unwrap();
    serde_json::from_str(&wire).unwrap()
}

// Compare every wet column and both velocity components against the steady
// solver. This is a local replay regression, never an unlock condition.
fn compare_cells(a: &Water, b: &Water) {
    assert!((a.total_volume() - b.total_volume()).abs() < 0.001);
    let r = a.region();
    for z in 0..r.cells_z {
        for x in 0..r.cells_x {
            let at = r.column_centre(x, z);
            let p = Vec3::new(at.x, 2., at.y);
            match (a.sample(p), b.sample(p)) {
                (Some(u), Some(v)) => {
                    assert!(
                        (u.water_depth - v.water_depth).abs() < 0.001,
                        "depth at {p:?}"
                    );
                    assert!(u.current.distance(v.current) < 0.001, "current at {p:?}");
                }
                (None, None) => {}
                _ => panic!("wet footprint differs at {p:?}"),
            }
        }
    }
    assert_dry_routes(b);
}

#[test]
#[ignore = "slow: replay layered water after a save, unload and late join"]
fn wet_cells_resume_from_only_the_saved_clock_under_either_drain() {
    let mut clock = Cycle::default();
    let mut steady = Projection::default();
    let mut guest = Projection::default();
    for blocked in [false, true] {
        assert!(clock.pull(blocked));
        let drain = if blocked { RELIEF } else { DRAIN };
        let mut away = false;
        while clock.active() {
            clock.advance();
            steady.follow(clock, 1);
            let t = clock.tick();
            if t == FEED / 4 || t == drain - HZ {
                // Save during inflow and again shortly before drainage.
                clock = checkpoint(clock);
                assert!(!clock.pull(!blocked));
                guest = Projection::default();
                away = true;
            }
            if t == FEED / 2 || t == drain + HZ {
                let snapshot = checkpoint(clock);
                let mut replayed = 0;
                let start = Instant::now();
                loop {
                    let steps = guest.follow(snapshot, 16);
                    assert!(steps <= 16);
                    if steps == 0 {
                        break;
                    }
                    replayed += steps;
                    assert!(replayed < END);
                }
                assert_eq!(replayed, t);
                println!(
                    "blocked={blocked} restored {t} ticks in {:?}",
                    start.elapsed()
                );
                assert!(steady.water().unwrap().total_volume() > 0.5);
                away = false;
            }
            if !away {
                guest.follow(clock, 1);
                assert_eq!(guest.follow(clock, END), 0);
                if clock.active() && (t == FEED / 2 || t == drain + HZ || t == FEED || t == END - 1)
                {
                    compare_cells(steady.water().unwrap(), guest.water().unwrap());
                }
            }
        }
        let saved = checkpoint(clock);
        assert!(saved.revealed());
        assert!(steady.water().is_none() && guest.water().is_none());
        let mut late = Projection::default();
        assert_eq!(late.follow(saved, END), 0);
        assert!(late.water().is_none());
    }
}
