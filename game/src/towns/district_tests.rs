use super::{MapTowns, NearTowns};
use engine::prelude::*;
use std::sync::Arc;

/// Repeated host decisions in both directions. Check between the samples too.
/// This catches a graph that connects two decks through space or cuts a corner.
pub(super) fn round_trip(
    world: &World,
    towns: &Arc<MapTowns>,
    entry: [f32; 3],
    visit: Vec3,
    id: &str,
    floor: impl Fn([f32; 3]) -> Option<f32>,
) -> EngineResult<()> {
    use crate::nav::{Routes, WalkMap};
    let entrance = Vec3::from_array(entry);
    let mut routes = Routes::new(
        Arc::new(WalkMap::open([-1., -1., 1., 1.])),
        Some(towns.clone()),
    );

    for (start, end) in [(entrance, visit), (visit, entrance)] {
        let (net, _) = towns.street_route(start.to_array(), end.to_array());
        assert!(net.unwrap().path(start, end).is_some(), "unreachable {id}");
        let mut p = start;
        for _ in 0..8000 {
            if p.distance(end) < 0.32 {
                break;
            }
            let target = Vec3::from_array(routes.steer(
                1,
                p.to_array(),
                end.to_array(),
                end.to_array(),
                false,
            ));
            let delta = (target - p).with_y(0.);
            let mut next = p + delta.clamp_length_max(0.25);
            next.y = floor(next.to_array()).unwrap_or_else(|| {
                panic!("{id} left walk at {next:?} from {p:?} towards {target:?}")
            });
            assert!(
                !world.solid_blocks(next, 0.30),
                "{id} blocked at {next:?} towards {target:?}"
            );
            p = next;
        }
        assert!(
            p.distance(end) < 0.32,
            "{id} stopped at {p:?} before {end:?}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "slow: draw the actual holds and follow the streets to every service"]
fn from_market_to_every_hold_and_back() -> EngineResult<()> {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
    let land = Arc::new(crate::land::game_continent(
        &data,
        crate::land::game_area()?,
        8.,
    )?);
    let towns = Arc::new(MapTowns::new(land.clone()));
    let encounters =
        crate::encounters::EncountersFile::load(&data.join("encounters.json")).unwrap();
    let gate = crate::gate::Land::new(land.clone(), towns.clone(), &encounters);
    let mut world = World::new();
    let mut stream = NearTowns::new(towns.clone());
    assert_eq!(towns.holds.len(), 3);
    for (site, net) in &towns.holds {
        let place = &land.map.places[site.town];
        let id = &place.id;
        let entry = Vec3::from_array(site.entry);
        assert_eq!(stream.draw_now(&mut world, entry)?.as_ref(), Some(id));
        let plan = towns.plan_of(id).unwrap();
        let (market, _) = crate::gate::market_spot(&plan.plan).unwrap();
        let m = market.map(|x| x as f32);
        let map = towns.walk_at(m).expect("market walk");
        assert!(
            map.path(m, [entry.x, entry.z], 500_000).is_some(),
            "{id}: market to ramp"
        );
        for segment in net.walks().flat_map(|lane| lane.windows(2)) {
            // The centreline alone misses pillars that clip a companion
            // walking alongside the player. Sample both sides between nodes.
            let (a, b) = (segment[0], segment[1]);
            let across = Vec3::Y.cross(b - a).normalize_or_zero();
            for t in [0., 0.5, 1.] {
                for offset in [-1., 0., 1.] {
                    let p = a.lerp(b, t) + across * offset;
                    assert!(!world.solid_blocks(p, 0.42), "{id}: blocked {p:?}");
                    let floor = land.height(p.x, p.z);
                    assert!(
                        (floor - p.y).abs() < 0.25,
                        "{id}: floor {floor} under {p:?}"
                    );
                }
            }
        }
        let mut count = 0;
        for stop in
            crate::gate::venue_stops(&land.map).filter(|s| s.spot.place.as_ref() == Some(id))
        {
            let at = gate.start(&stop.spot).unwrap().at;
            let name = &stop.name;
            assert_eq!(
                towns.district_at(at).unwrap().district_name(),
                place.district_name()
            );
            assert!(!world.solid_blocks(Vec3::from_array(at), 0.42), "{name}");
            round_trip(
                &world,
                &towns,
                site.entry,
                Vec3::from_array(at),
                name,
                |[x, _, z]| Some(land.height(x, z)),
            )?;
            count += 1;
        }
        assert_eq!(count, place.venues.len());
        assert!(count >= 3);
    }
    Ok(())
}
