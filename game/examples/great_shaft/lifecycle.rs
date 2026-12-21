//! Exercise the real async prepare / install / retire path.
//! Time only the shaft's share of the frame. Check for retained entities
//! and bodies even when memory allocators keep their pools at high water.
use super::*;
use solvane_game::host::{Host, OpenGround};
use std::time::{Duration, Instant};

pub(super) fn measure(mut shaft: Shaft, data: &std::path::Path) -> EngineResult<()> {
    let rules = Box::leak(Box::new(solvane_rules::Rules::load(data).unwrap()));
    let mut host = Host::new(rules, OpenGround, "Forge", Vec::new());
    shaft.register(&mut host);
    let mut world = World::new();
    let far = shaft.origin + Vec3::X * 500.;
    let rail = shaft.origin - Vec3::X * 6.;
    let who = host.join("Observer", far.to_array(), 0.);
    let place = |p: Vec3| Place::new(p.x, p.y, p.z);
    if std::env::var("SOLVANE_SHAFT_PROBE").as_deref() == Ok("render") {
        return retirement(shaft, host, far);
    }
    let start = Instant::now();
    for cold in [true, false] {
        assert_eq!(
            Shaft::warm_falls(std::slice::from_mut(&mut shaft), &mut world)?,
            cold
        );
    }
    println!("covered waterfall registration {:?}", start.elapsed());
    let eye = world.spawn_pivot(place(far));
    let counts = |w: &World| (w.entity_count(), w.body_count().0);
    let empty = counts(&world);
    let mut active = None;
    for at in [far, rail, far, rail, far] {
        host.put_player(who, at.to_array(), 0.);
        world.set_place(eye, place(at))?;
        host.tick();
        let start = Instant::now();
        let mut worst = Duration::ZERO;
        loop {
            let frame = Instant::now();
            shaft.sync(&mut world, &host, eye, 1. / 60.)?;
            worst = worst.max(frame.elapsed());
            if at == far || counts(&world).1 > empty.1 {
                break;
            }
            assert!(
                start.elapsed().as_secs() < 60,
                "worker did not install the hoist"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
        let ready = start.elapsed();
        let mut samples = Vec::new();
        for n in 0..1800 {
            if n % 3 == 0 {
                host.tick();
            }
            let frame = Instant::now();
            shaft.sync(&mut world, &host, eye, 1. / 60.)?;
            samples.push(frame.elapsed().as_nanos());
            world.tick_physics(1. / 60.);
        }
        samples.sort_unstable();
        let live = counts(&world);
        println!("entities/bodies {live:?}, ready {ready:?}, worst install/retire {worst:?}, sync median {} ns, p95 {} ns, textures {}", samples[900],samples[1710],world.texture_count());
        // Observe the whole process after every visit, including retained allocator pools.
        if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
            if let Some(rss) = status.lines().find(|line| line.starts_with("VmRSS:")) {
                println!("{rss}");
            }
        }
        if at == far {
            assert_eq!(live, empty);
        } else {
            assert_eq!(live, *active.get_or_insert(live));
        }
    }
    Ok(())
}

// A bare World doesn't run the app's end-of-frame texture sweep. Mount
// synchronously here so each visit happens at a reproducible frame.
fn retirement(mut shaft: Shaft, host: Host, far: Vec3) -> EngineResult<()> {
    let settings = Settings::default().window(512, 288).vsync(false);
    let mut baseline = None;
    let mut loaded = None;
    let mut frame = 0;
    let mut eye = None;
    Engine::run_with_settings("Forge retirement", settings, move |w, _| {
        let eye = *eye.get_or_insert_with(|| w.spawn_pivot(Place::new(far.x, far.y, far.z)));
        match frame {
            1 | 9 => shaft.draw_now(w)?,
            5 | 13 => shaft.sync(w, &host, eye, 1. / 60.)?,
            4 | 8 | 12 | 16 => {
                let live = (w.entity_count(), w.body_count().0, w.texture_count());
                println!("frame {frame}: entities/bodies/textures {live:?}");
                let sample = if frame % 8 == 0 {
                    &mut baseline
                } else {
                    &mut loaded
                };
                assert_eq!(live, *sample.get_or_insert(live));
                if frame == 16 {
                    let active = loaded.unwrap();
                    assert!(active.0 > live.0 && active.1 > live.1 && active.2 > live.2);
                    println!("retirement passed");
                }
            }
            _ => {}
        }
        w.look_at_up(shaft.origin + Vec3::new(-8., 2., 0.), shaft.origin, Vec3::Y);
        frame += 1;
        Ok(())
    })
}
