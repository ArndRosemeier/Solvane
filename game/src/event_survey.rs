//! How often each world event finds a place on the real land, with every camp
//! and pocket a player has round them there, through the host's own planner.
use super::{prepare_land, Land};
use solvane_areas::life::LifeLand;
use solvane_game::ambient::CritterLand;
use solvane_game::host::{overland::OverlandStreamer, Host, OpenGround};
use solvane_rules::happenings::Kind;
use solvane_rules::{rng::Rng, test_rules};
use std::sync::Arc;
use std::time::{Duration, Instant};

const SPOTS: usize = 30;

/// Whoever is out in open country has a good chance to see each of these.
#[test]
#[ignore = "slow: builds the world and its camps"]
fn events_find_their_places_among_the_real_camps() {
    let rules = test_rules();
    let Land {
        continent,
        area,
        camps,
        overland_guidelines,
        encounters,
        looks,
        ..
    } = prepare_land(rules).unwrap();
    let land = Arc::new(CritterLand {
        area,
        continent: continent.clone(),
    });
    let mut host = Host::new(rules, OpenGround, "Event survey", vec![]);
    let floor = continent.clone();
    let mut stream = OverlandStreamer::new(
        overland_guidelines,
        continent.clone(),
        land.clone(),
        looks,
        rules,
        move |x, z, y| Ok(y.unwrap_or_else(|| floor.height(x, z))),
    )
    .with_encounters(&mut host, camps, &encounters);
    host.set_clock(1000.0);
    let who = host.join("Ava", [0.0; 3], 0.0);
    let mut rng = Rng::new(3);
    let kinds = [
        Kind::FallenStar,
        Kind::MoonNight,
        Kind::Migration,
        Kind::WhiteStag,
    ];
    let mut found = [0; 4];
    let mut slowest = Duration::ZERO;
    let mut spots = 0;
    while spots < SPOTS {
        let [x, z] = [rng.range([-7000.0, 7000.0]), rng.range([-7000.0, 7000.0])];
        let region = &continent.map.regions[continent.region_index(x, z)].id;
        if !rules.events.herd.regions.contains(region) || land.habitat(x, z) != Some("meadow") {
            continue;
        }
        spots += 1;
        host.put_player(who, [x, continent.height(x, z), z], 0.0);
        let mut here = vec![];
        for (kind, found) in kinds.into_iter().zip(&mut found) {
            stream.call_event(kind);
            let since = Instant::now();
            loop {
                stream.sync(&mut host, usize::MAX).unwrap();
                if stream.take_event_nowhere() == Some(kind) {
                    break;
                }
                if host
                    .events()
                    .now
                    .as_ref()
                    .is_some_and(|now| now.kind == kind)
                {
                    *found += 1;
                    here.push(kind.id());
                    break;
                }
                assert!(
                    since.elapsed() < Duration::from_secs(60),
                    "{} is looked for too long",
                    kind.id()
                );
                std::thread::sleep(Duration::from_millis(1));
            }
            slowest = slowest.max(since.elapsed());
        }
        // A start for a run of the game that looks at them (`SOLVANE_AT`).
        println!("{x:.0},{z:.0} in {region}: {here:?}");
    }
    let share = kinds
        .map(Kind::id)
        .into_iter()
        .zip(found)
        .collect::<Vec<_>>();
    println!("of {SPOTS} places: {share:?}, the slowest look took {slowest:.1?}");
    for (kind, found) in share {
        assert!(
            found * 2 >= SPOTS,
            "{kind} finds a place from {found} of {SPOTS}"
        );
    }
}
