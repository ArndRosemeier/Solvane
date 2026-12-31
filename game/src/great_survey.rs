//! What crosses the wild (`great` in the region files) finds its way on the real
//! land, with every camp and place there, through the host's own planner.
use super::{prepare_land, Land};
use solvane_areas::life::open_walk;
use solvane_base::flat;
use solvane_game::ambient::CritterLand;
use solvane_game::host::{great::Shut, overland::OverlandStreamer, Host, OpenGround};
use solvane_game::intent::{Cheat, Intent};
use solvane_rules::{rng::Rng, test_rules};
use std::sync::Arc;
use std::time::{Duration, Instant};

const SPOTS: usize = 12;
/// The game looks again every 20 s while somebody is there: so many looks count here.
const LOOKS: usize = 3;
/// The map of a region has a sign for every so many metres.
const MAP_M: f32 = 30.0;

/// Whoever is out in the wild of a region that has any meets one of its great
/// things from most places where one can walk. Prints every region and place
/// (`GREAT_REGION`: only the regions whose id has this in it).
#[test]
#[ignore = "slow: builds the world and its camps"]
fn great_things_find_their_way_from_most_places() {
    let rules = test_rules();
    let Land { continent, area, camps, overland_guidelines, encounters, looks, .. } = prepare_land(rules).unwrap();
    let land = Arc::new(CritterLand { area, continent: continent.clone() });
    let by_place = |at| continent.map.places.iter().any(|p| flat::dist(p.at, at) < p.footprint_m.unwrap_or(0.0) + 60.0);
    let mut poor = vec![];
    let only = engine::env::text("GREAT_REGION").unwrap_or_default();
    let with: Vec<String> = (overland_guidelines.life().regions.iter()).filter(|(id, r)| r.great.is_some() && id.contains(&only)).map(|(id, _)| id.clone()).collect();
    assert!(!with.is_empty());
    let mut rng = Rng::new(3);
    let mut host = Host::new(rules, OpenGround, "Great survey", vec![]);
    let floor = continent.clone();
    let mut stream = OverlandStreamer::new(overland_guidelines.clone(), continent.clone(), land, looks, rules, move |x, z, y| Ok(y.unwrap_or_else(|| floor.height(x, z))))
        .with_encounters(&mut host, camps, &encounters);
    host.set_clock(1000.0);
    let who = host.join("Ava", [0.0; 3], 0.0);
    // Nobody hears of a great thing once the wild has killed them.
    host.apply_intent(who, Intent::Cheat(Cheat::God(true)));
    for id in &with {
        let region = continent.map.regions.iter().position(|r| &r.id == id).unwrap();
        let ends = |axis: usize| {
            let all = || continent.map.regions[region].outline.iter().flatten().map(|p| p[axis]);
            [all().fold(f32::MAX, f32::min), all().fold(f32::MIN, f32::max)]
        };
        let (wide, long) = (ends(0), ends(1));
        host.put_player(who, [(wide[0] + wide[1]) * 0.5, 0.0, (long[0] + long[1]) * 0.5], 0.0);
        stream.sync(&mut host, usize::MAX).unwrap();
        println!("{id}: `.` open to something big, `f` fields and towns, `k` kept clear, `^` rock, water, steep, `c` a camp, `p` a place");
        for j in 0..=((long[1] - long[0]) / MAP_M) as i32 {
            let sign = |i: i32| {
                let at = [wide[0] + i as f32 * MAP_M, long[0] + j as f32 * MAP_M];
                if continent.region_index(at[0], at[1]) != region {
                    return ' ';
                }
                match stream.great_ground(&host, at) {
                    Ok(()) => '.',
                    Err(Shut::Worked) => 'f',
                    Err(Shut::Kept) => 'k',
                    Err(Shut::Rough) => '^',
                    Err(Shut::Camp) => 'c',
                    Err(Shut::Place) => 'p',
                }
            };
            println!("{}", (0..=((wide[1] - wide[0]) / MAP_M) as i32).map(sign).collect::<String>());
        }
        let (mut found, mut spots, mut wild, mut last) = (0, 0, vec![], None);
        while spots < SPOTS {
            let [x, z] = [rng.range(wide), rng.range(long)];
            if continent.region_index(x, z) != region || continent.coast_distance(x, z) < 60.0 || by_place([x, z]) || !open_walk(&continent, [x, z], None)
                || last.is_some_and(|at| flat::dist(at, [x, z]) < 500.0)
            {
                continue;
            }
            spots += 1;
            host.put_player(who, [x, continent.height(x, z), z], 0.0);
            let since = Instant::now();
            let called = stream.call_great(&mut host, None);
            assert!(called.is_some());
            let mut looks = 1;
            let sets_out = loop {
                stream.sync(&mut host, usize::MAX).unwrap();
                host.tick();
                let (under_way, nowhere) = stream.great_under_way();
                if let Some(c) = under_way.first().map(|&c| &host.camps()[c]) {
                    break Some((c.name.clone(), c.at));
                }
                if nowhere {
                    looks += 1;
                    if looks > LOOKS {
                        break None;
                    }
                    stream.call_great(&mut host, called.as_deref());
                }
                assert!(since.elapsed() < Duration::from_secs(60), "{id}: looked for too long");
                std::thread::sleep(Duration::from_millis(1));
            };
            found += usize::from(sets_out.is_some());
            match &sets_out {
                Some((name, at)) => println!("{id} {x:.0},{z:.0}: {name} sets out {:.0} m away ({:.1?})", flat::dist([x, z], *at), since.elapsed()),
                None => println!("{id} {x:.0},{z:.0}: no way ({:.1?})", since.elapsed()),
            }
            // The next stands far from this one, and calling another sends it away.
            last = sets_out.map(|(_, at)| at);
            wild.push([x, z]);
        }
        // Each of its things by itself: what comes only round a place from all sides of it, the
        // others at the first spots of before.
        for sight in overland_guidelines.life().regions[id].great.iter().flat_map(|g| &g.may) {
            let place = sight.round.as_ref().map(|r| (continent.map.places.iter().find(|p| p.id == r.place).unwrap().at, r.m));
            let mut ways = 0;
            for (i, spot) in wild.iter().enumerate().take(8) {
                let [x, z] = place.map_or(*spot, |(at, m)| {
                    let [x, _, z] = flat::ahead([at[0], 0.0, at[1]], i as f32 * 45.0, m * 0.5);
                    [x, z]
                });
                host.put_player(who, [x, continent.height(x, z), z], 0.0);
                assert_eq!(stream.call_great(&mut host, Some(&sight.id)).as_ref(), Some(&sight.id));
                let since = Instant::now();
                let mut looks = 1;
                let way = loop {
                    stream.sync(&mut host, usize::MAX).unwrap();
                    // What comes up knocks for a while first.
                    host.tick();
                    let (under_way, nowhere) = stream.great_under_way();
                    if nowhere && looks < LOOKS {
                        looks += 1;
                        stream.call_great(&mut host, Some(&sight.id));
                    } else if nowhere || !under_way.is_empty() {
                        break under_way.first().map(|&c| host.camps()[c].clone());
                    }
                    assert!(since.elapsed() < Duration::from_secs(60), "{id}: looked for too long");
                    std::thread::sleep(Duration::from_millis(1));
                };
                if let Some(camp) = way {
                    ways += 1;
                    let (route, high) = (camp.patrol.unwrap().route, camp.flies);
                    let off = |p: &[f32; 2]| flat::dist([camp.at[0] + p[0], camp.at[1] + p[1]], [x, z]);
                    let least = route.iter().map(off).fold(f32::MAX, f32::min);
                    let air = high.iter().copied().reduce(f32::min).zip(high.iter().copied().reduce(f32::max));
                    let air = air.map_or(String::new(), |(low, top)| format!(", {low:.0} to {top:.0} m high"));
                    println!("{id} {x:.0},{z:.0}: {} ({}) begins {:.0} m and passes {least:.0} m off{air}", camp.name, sight.id, off(&route[0]));
                }
                stream.end_great(&mut host);
                // Nobody is near any more, so it goes.
                host.put_player(who, [x, continent.height(x, z), z + 3000.0], 0.0);
                while !stream.great_under_way().0.is_empty() {
                    host.tick();
                    stream.sync(&mut host, usize::MAX).unwrap();
                }
            }
            println!("{id}: {} finds a way to {ways} of 8", sight.id);
            if ways < 4 {
                poor.push(format!("{id}: {} to {ways} of 8", sight.id));
            }
        }
        println!("{id}: {found} of {SPOTS}");
        if found * 2 < SPOTS {
            poor.push(format!("{id}: {found} of {SPOTS}"));
        }
    }
    assert!(poor.is_empty(), "{poor:?}");
}
