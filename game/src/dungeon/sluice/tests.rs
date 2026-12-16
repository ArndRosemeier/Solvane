use super::*;
use engine::water::WaterTerrain;
use solvane_areas::dungeon::Warren;
use solvane_rules::sluice::{CHARGE, DRAIN, DT, END, FEED, HZ, RELIEF};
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
}

impl WaterTerrain for Crypt {
    fn density(&self, p: Vec3) -> f32 {
        let rock = self.0.carve(p.to_array(), 30. - p.y);
        if raised(p.x, p.z) {
            rock.max(2.75 - p.y)
        } else {
            rock
        }
    }
}

fn layered() -> Water {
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
    let region = WaterRegion::new(Vec2::new(-2., -5.), Vec2::new(16., 5.), CELL, -3., 32.);
    Water::new(region, &crypt)
}

#[test]
#[ignore = "slow: solve and probe two full layered Ossuary floods"]
fn surge_parts_around_the_tomb_and_recedes_even_with_a_blocked_grate() {
    probe_flood(layered);
}

#[test]
#[ignore = "slow: solve and probe both drain paths on the live channel bed"]
fn the_visible_channel_splits_and_drains_on_the_host_clock() {
    probe_flood(basin);
}

fn probe_flood(make_water: fn() -> Water) {
    let mut section = Projection::new(make_water);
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
            if tick == FEED {
                assert!(sheet(water.region(), Vec3::ZERO, |p| water.sample(p))
                    .unwrap()
                    .is_some());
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
            // An unroofed span extends to infinity. A high sample can
            // report the lower pool, with negative depth at the probe.
            // In the layered fixture both upper spans must be empty.
            if region.y_max > 14. {
                assert!(
                    water.sample(at(14.)).is_none() && water.sample(at(31.)).is_none(),
                    "leak above {p:?}"
                );
            } else if let Some(s) = water.sample(at(14.)) {
                assert!(s.surface_y < 2.75, "overtopped bank at {p:?}: {s:?}");
            }
            if raised(p.x, p.y) {
                assert!(water.sample(at(3.)).is_none(), "flooded dry path at {p:?}");
            }
        }
    }
}

#[test]
fn a_stale_packet_cannot_restart_a_dry_or_revealed_site() {
    let mut clock = Cycle::default();
    let mut view = Projection::new(layered);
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
    let mut steady = Projection::new(layered);
    let mut guest = Projection::new(layered);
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
                guest = Projection::new(layered);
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
        let mut late = Projection::new(layered);
        assert_eq!(late.follow(saved, END), 0);
        assert!(late.water().is_none());
    }
}

#[test]
fn sluice_water_shares_wet_corners_and_stays_local() {
    // Two pairs of wet columns on opposite sides of the tomb. No solver
    // startup or thread pool is needed to exercise the exact surface path.
    let region = WaterRegion::new(Vec2::new(4., -1.5), Vec2::new(5., 1.5), 0.5, -3., 3.);
    let origin = Vec3::new(100., 10., -50.);
    assert!(sheet(&region, origin, |_| None).unwrap().is_none());
    let wet = sheet(&region, origin, |p| {
        assert_eq!(p.y, 2.);
        (!raised(p.x, p.z)).then_some(WaterSample {
            surface_y: 1.5,
            depth: -0.5,
            water_depth: 1.5 - bed(p.x),
            capped: false,
            pressure_head: 0.,
            current: if p.z < 0. { Vec2::ZERO } else { Vec2::X * 4. },
        })
    })
    .unwrap()
    .unwrap();
    // Engine still water in world space, at the simulated surface, one body
    // per side of the tomb is fine: each side stays where its columns were.
    let at = |x: f32, z: f32| wet.surface_at(origin.x + x, origin.z + z);
    for z in [-1.25, 1.25] {
        assert!((at(4.5, z).unwrap() - 11.5).abs() < 1e-4, "side {z}");
    }
    assert_eq!(at(4.5, 0.), None, "water over the tomb");
    assert_eq!(at(4.5, 3.), None, "water past the bank");
    assert!(wet.depth_at(origin.x + 4.5, origin.z + 1.25).unwrap() > 0.);
    let surface = include_str!("../sluice.rs");
    let projection = include_str!("projection.rs");
    assert!(surface.lines().any(|line| line == "mod projection;"));
    assert!(projection.contains(".accept(target)") && projection.contains(".advance()"));
    for primitive in [
        "struct Cycle",
        ".blocked",
        ".releases",
        "const END:",
        ".set_water(",
    ] {
        assert!(!projection.contains(primitive) && !surface.contains(primitive));
    }
    for primitive in [
        ".add_source(",
        ".remove_source(",
        "WaterSource",
        ".advance()",
    ] {
        assert!(!surface.contains(primitive));
    }
}

#[test]
fn a_late_worker_reply_cannot_revive_a_retired_surface() {
    let (request, work) = mpsc::sync_channel(1);
    let (done, reply) = mpsc::sync_channel(1);
    let mut worker = Worker {
        request,
        reply,
        sent: None,
        busy: false,
    };
    let mut clock = Cycle::default();
    assert!(clock.pull(false));
    clock.advance();
    assert!(matches!(worker.poll(Some(clock)).unwrap(), Frame::Pending));
    assert_eq!(work.try_recv().unwrap(), Some(clock));
    clock.advance();
    assert!(matches!(worker.poll(Some(clock)).unwrap(), Frame::Pending));
    assert!(work.try_recv().is_err());
    assert!(done.try_send(Ok(Frame::Pending)).is_ok());
    assert!(matches!(worker.poll(Some(clock)).unwrap(), Frame::Pending));
    assert_eq!(work.try_recv().unwrap(), Some(clock));
    assert!(done.try_send(Ok(Frame::Ready(None))).is_ok());
    assert!(matches!(worker.poll(None).unwrap(), Frame::Pending));
    assert_eq!(work.try_recv().unwrap(), None);
}
