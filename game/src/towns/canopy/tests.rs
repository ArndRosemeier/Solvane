use super::*;
use crate::towns::{MapTowns, NearTowns};
use std::sync::Arc;

#[test]
#[ignore = "slow: build both Emerald Reach capitals, their physical decks and water"]
fn canopy_towns_keep_the_upper_floor_and_release_the_river() -> EngineResult<()> {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
    let land = Arc::new(crate::land::game_continent(
        &data,
        crate::land::game_area()?,
        8.,
    )?);
    let rules = solvane_rules::Rules::load(&data).unwrap();
    let book =
        solvane_rules::quests::QuestBook::load(data.join("world/veridia/quests.json"), &rules)
            .unwrap();
    let towns = Arc::new(MapTowns::new(land.clone()));
    assert_eq!(land.groves.len(), 2);
    let encounters =
        crate::encounters::EncountersFile::load(&data.join("encounters.json")).unwrap();
    let gate = crate::gate::Land::new(land.clone(), towns.clone(), &encounters);
    let list = solvane_areas::destinations::Destinations::load(&data, "veridia").unwrap();
    let list = crate::gate::with_found(list, &land);
    let mut world = World::new();
    let mut stream = NearTowns::new(towns.clone());
    let count = world.entity_count();
    for site in &land.groves {
        let id = &land.map.places[site.town].id;
        let spot = list
            .destinations
            .iter()
            .find(|d| d.spot.place.as_ref() == Some(id) && d.spot.spot.as_deref() == Some("canopy"))
            .unwrap();
        let feet = Vec3::from_array(gate.start(&spot.spot).unwrap().at);
        let district = District::new(*site, &land);
        let sites = district.sites()?;
        check_banks(&district, &sites, &land);
        let cold = MapTowns::new(land.clone());
        assert!((cold.restore_floor(feet.to_array()) - feet.y).abs() < 0.05);
        let ground = land.height(feet.x, feet.z);
        assert!(feet.y - ground > 20.);
        assert!((cold.restore_floor([feet.x, ground, feet.z]) - ground).abs() < 0.05);
        assert_eq!(
            stream.draw_now(&mut world, feet)?.as_deref(),
            Some(id.as_str())
        );
        check_river(&world, &land, *site)?;
        assert_eq!(world.fx_volumes().len(), 12);
        assert!(!world.solid_blocks(feet, 0.35));
        let deck = towns
            .canopies
            .iter()
            .find(|d| d.site.town == site.town)
            .unwrap();
        check_approach(&world, deck, &land)?;
        assert_eq!(&towns.district_at(feet.to_array()).unwrap().id, id);
        assert!(towns.district_at([feet.x, ground, feet.z]).is_none());
        let trunk = deck.origin() + sites[0].base.position + Vec3::Y * 10.;
        assert!(towns.blocks_sight(trunk - Vec3::X * 10., trunk + Vec3::X * 10.));
        let town = towns.plan_of(id).unwrap();
        let (market, _) = crate::gate::market_spot(&town.plan).unwrap();
        let [x, _, z] = site.entry;
        let [mx, mz] = market.map(|v| v as f32);
        let streets = towns.walk_at([mx, mz]).expect("market street");
        assert!(
            streets.path([mx, mz], [x, z], 500_000).is_some(),
            "no walk from {id} market"
        );
        let posts = crate::townsfolk::town_posts(&town.plan, &book, id, &land.map).unwrap();
        let place = &land.map.places[site.town];
        let mut visited = 0;
        for (person, post) in posts {
            if person.venue().is_none() {
                continue;
            }
            visited += 1;
            let [x, z, yaw] = post.spot;
            let y = post.height(&town.plan, &|x, z| land.height(x, z))?;
            let stand = Vec3::new(x as f32, y, z as f32);
            let stop = list
                .destinations
                .iter()
                .find(|d| {
                    d.spot.place.as_ref() == Some(id) && d.spot.spot.as_ref() == Some(&person.post)
                })
                .expect("venue destination");
            let visit = Vec3::from_array(gate.start(&stop.spot).unwrap().at);
            let face = Vec3::new(yaw.cos() as f32, 0., yaw.sin() as f32);
            assert!(visit.distance(stand + face * crate::townsfolk::TALK_FRONT_M as f32) < 0.06);
            for pos in [stand, visit] {
                assert!(!world.solid_blocks(pos, 0.35), "{} at {pos:?}", person.id);
                assert!((cold.restore_floor(pos.to_array()) - y).abs() < 0.05);
            }
            check_journey(&world, &towns, deck, visit, &person.id)?;
        }
        assert_eq!(visited, place.venues.len());
        assert!(visited >= 7);
        if site.style == Style::Arbor {
            // The ring below is a shorter crossing. Force a trip up each
            // spiral by choosing the actual crest instead of a nearby shop.
            let mut climbs = 0;
            for line in deck.warm()?.network.walks() {
                let top = *line.iter().max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
                if top.y > line.first().unwrap().y.max(line.last().unwrap().y) + 10. {
                    check_journey(&world, &towns, deck, top, "high walk")?;
                    climbs += 1;
                }
            }
            assert_eq!(climbs, 3);
        }
        let me = world.spawn(Shape::box_at(
            (0., 0.9, 0.),
            (0.6, 1.8, 0.6),
            rgb(255, 255, 255),
        )?);
        world.set_place(me, Place::new(feet.x, feet.y + 0.05, feet.z))?;
        world.add_character(me, Character::default().swims().climb(Climb::default()))?;
        for _ in 0..45 {
            world.walk(me, Vec3::ZERO)?;
            world.tick_physics(1. / 60.);
        }
        let y = world.world_transform(me)?.w_axis.y;
        assert!(
            (y - feet.y).abs() < 0.22,
            "{id} feet {feet:?} settled at {y}"
        );
        world.despawn(me);
        for _ in 0..10000 {
            stream.update(&mut world, &[Vec3::new(-30000., 0., -30000.)])?;
            if !stream.take_gone().is_empty() {
                break;
            }
        }
        assert_eq!(world.entity_count(), count);
        assert!(world.still_waters().is_empty());
        assert_eq!(world.fx_volumes().len(), 0);
        assert_eq!(world.particles_mut().running(), 0);
    }
    Ok(())
}

fn check_approach(world: &World, d: &District, land: &Continent) -> EngineResult<()> {
    let a = Vec3::from_array(d.site.entry);
    let target = d.sites()?[0].terrace.center + d.origin();
    let direction = (target - a).with_y(0.).normalize();
    let b = target - direction * 32.;
    let floor = &d.warm()?.floor;
    // Follow the centre by finding the opening underfoot at each step.
    // The span bows sideways, so look both sides of the previous sample.
    let side = Vec3::Y.cross(direction);
    let mut off = 0.;
    let n = (a.distance(b) * 2.) as usize;
    for i in 1..n {
        let p = a.lerp(b, i as f32 / n as f32);
        let mut hits = Vec::new();
        for j in -12..=12 {
            let shift = off + j as f32 * 0.25;
            let q = p + side * shift - d.origin();
            if let Some(y) = floor.height_at(q.x, q.z, q.y - 1., q.y + 7.) {
                hits.push((shift, q.with_y(y) + d.origin()));
            }
        }
        assert!(!hits.is_empty(), "lost climbing street at {p:?}");
        let (x, feet) = hits[hits.len() / 2];
        off = x;
        assert!((d.floor(feet.to_array(), false).unwrap() - feet.y).abs() < 0.05);
        let ground = land.height(feet.x, feet.z);
        assert!(
            ground <= feet.y + 0.25,
            "ground {ground} through ascent at {feet:?}"
        );
        assert!(
            !world.solid_blocks(feet, 0.32),
            "blocked ascent at {feet:?}"
        );
    }
    Ok(())
}

fn check_river(world: &World, land: &Continent, site: Grove) -> EngineResult<()> {
    use solvane_areas::continent::canopy::FALLS;
    let pools = world.still_waters();
    assert_eq!(pools.len(), FALLS.len() + 1);
    for drop in FALLS {
        for fall in river::sheets(site, drop, 1) {
            let lip = fall.lip;
            let impact = fall.impact()?;
            for side in [-0.3, 0., 0.3] {
                let x = lip.x + side * fall.width;
                for p in [lip + Vec3::Z * 1.5, impact] {
                    let y = pools
                        .iter()
                        .find_map(|(_, pool)| pool.surface_at(x, p.z))
                        .expect("unbroken river");
                    assert!((y - p.y).abs() < 0.01, "sheet at {p:?}, pool at {y}, x {x}");
                    assert_eq!(land.water_level(x, p.z), Some(y));
                }
            }
        }
    }
    Ok(())
}

/// Repeated host decisions in both directions. Check between the samples too.
/// This catches a graph that connects two decks through space or cuts a corner.
fn check_journey(
    world: &World,
    towns: &Arc<MapTowns>,
    d: &District,
    visit: Vec3,
    id: &str,
) -> EngineResult<()> {
    use crate::nav::{Routes, WalkMap};
    let entrance = Vec3::from_array(d.site.entry);
    let mut routes = Routes::new(
        Arc::new(WalkMap::open([-1., -1., 1., 1.])),
        Some(towns.clone()),
    );
    let walk = d.warm()?;
    for (start, end) in [(entrance, visit), (visit, entrance)] {
        assert!(walk.network.path(start, end).is_some(), "unreachable {id}");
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
            next.y = d.floor(next.to_array(), false).unwrap_or_else(|| {
                panic!("{id} left deck at {next:?} from {p:?} towards {target:?}")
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

fn check_banks(district: &District, sites: &[city::Site], land: &Continent) {
    let site = &district.site;
    if site.style == Style::Arbor {
        let heart = district.origin() + city::HEART;
        for x in [-23., 0., 23.] {
            for z in [-23., 0., 23.] {
                let p = heart + Vec3::new(x, 0., z);
                let ground = land.height(p.x, p.z);
                assert!(ground > site.level(p.z) + 2., "wet heart tree at {p:?}");
            }
        }
    }
    for tree in sites {
        let root = district.origin() + tree.base.position;
        for l in tree
            .tree
            .limbs()
            .iter()
            .filter(|l| l.kind == great_tree::LimbKind::Root)
        {
            let tip = root + l.joints.last().unwrap().center;
            assert!(
                land.height(tip.x, tip.z) >= tip.y,
                "exposed root tip {tip:?}"
            );
        }
        assert!(
            land.height(root.x, root.z) >= root.y,
            "floating root at {root:?}"
        );
    }
}
