//! Offline census using the exact terrain, fixed masks and cell planner of
//! a solo host. Set SOLVANE_POPULATION_REPORT to also write a CSV of homes.
use super::{prepare_land, root, Population, Rules};
use solvane_areas::life::rules::{EMBASSY_M, FACTION_GAP_M, GROUP_GAP_M};
use solvane_areas::overland_cells::{overland_cell, CellPlanner};
use solvane_game::ambient::CritterLand;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufWriter, Write};

#[test]
#[ignore = "slow: builds the continent and surveys every streaming cell"]
fn wilderness_census() {
    let rules = Box::leak(Box::new(Rules::load(root().join("../data")).unwrap()));
    let land = prepare_land(rules).unwrap();
    let guide = land.overland_guidelines;
    let c = land.continent;
    let habitat = CritterLand {
        area: land.area,
        continent: c.clone(),
    };
    let levels = |id: &str| rules.creature(id).ok().map(|m| m.levels);
    let enemies = |a: &str, b: &str| {
        rules
            .faction(a)
            .is_ok_and(|f| f.enemies.iter().any(|e| e == b))
    };
    let rings = &guide.life().starters;
    for town in rings.towns.keys() {
        let place = c.map.places.iter().find(|p| &p.id == town).unwrap();
        let from = place.footprint_m.unwrap_or(0.) + rings.inner_m;
        let mut placed = vec![0u32; rings.bands.len()];
        for group in land.camps.iter().filter(|c| c.starter && c.id.starts_with(&format!("{town}_start_"))) {
            let d = solvane_areas::world::dist(group.at, place.at) - from;
            let b = rings.bands.iter().position(|b| d <= b.to_m + 1.).unwrap_or_else(|| panic!("{} lies outside its ring", group.id));
            let band = &rings.bands[b];
            placed[b] += 1;
            assert!(!group.mobs.is_empty() && group.mobs.len() <= band.most as usize);
            assert!(
                group.mobs.iter().all(|m| (band.levels[0]..=band.levels[1]).contains(&m.level)),
                "{}",
                group.id
            );
        }
        // Cliffs and water may leave a band short, but never by more than half.
        eprintln!("{town} has {placed:?} starter groups");
        assert!(placed.iter().zip(&rings.bands).all(|(n, b)| n * 2 >= b.count), "{town}: {placed:?}");
    }
    no_camp_by_the_circle(&land.camps, &c);

    let mut csv = engine::env::path("SOLVANE_POPULATION_REPORT").map(|path| BufWriter::new(std::fs::File::create(path).unwrap()));
    if let Some(out) = &mut csv {
        writeln!(
            out,
            "id,x,z,region,home,recipe,level,mobs,first_setting,noon,midnight"
        )
        .unwrap();
    }
    let mut planner = CellPlanner::new(guide.clone(), &c);
    let [x, z, r, b] = c.map.bounds;
    let (left, top) = overland_cell(x, z);
    let (right, bottom) = overland_cell(r, b);
    let mut ids = BTreeSet::new();
    let mut homes = Vec::new();
    let mut settled: Vec<Home> = land.camps.iter().filter(|c| !c.starter && c.patrol.is_none())
        .map(|c| Home { at: c.at, noon: c.out(12., 0.), creatures: c.mobs.iter().map(|m| m.creature.clone()).collect() })
        .collect();
    let mut regions = BTreeMap::new();
    let mut totals = [0usize; Population::ALL.len()];
    let mut baseline = CellPlanner::new(guide.clone(), &c);
    planner.set_population(Population::High);
    let mut dens = 0;
    for cz in top..=bottom {
        for cx in left..=right {
            let normal = baseline.eval_cell(cx, cz, &c, &habitat, &levels, &enemies);
            settled.extend(normal.iter().filter(|h| h.patrol.is_none()).map(|h| Home {
                at: h.at,
                noon: solvane_areas::places::out_at(&h.active, 12., Default::default()),
                creatures: h.mobs.iter().map(|m| m.creature.clone()).collect(),
            }));
            for h in planner.eval_cell(cx, cz, &c, &habitat, &levels, &enemies) {
                assert_eq!(overland_cell(h.at[0], h.at[1]), (cx, cz));
                assert!(ids.insert(h.id.clone()));
                let band = rings.bands.last().map_or(0., |b| b.to_m);
                assert!(!guide.field().crosses_starter(h.at, h.at, 0., band));
                let kind = h.pocket.as_deref().unwrap_or("open");
                if matches!(kind, "cave" | "tunnel") {
                    assert!(h.patrol.is_none());
                    for m in &h.mobs {
                        let (x, z) = (h.at[0] + m.at[0], h.at[1] + m.at[1]);
                        assert!(c.passage_floor(x, z).is_some() && c.rock_at(x, z).is_some());
                    }
                    dens += 1;
                }
                homes.push((h.at, &guide.life().recipes[&h.recipe]));
                let count = h.mobs.len();
                *regions.entry(h.region.clone()).or_insert(0usize) += count;
                let first = if !normal.iter().any(|n| n.id == h.id) {
                    Population::High
                } else if Population::Low.keeps_normal_home(h.seed) {
                    Population::Low
                } else {
                    Population::Normal
                };
                for total in &mut totals[first as usize..] {
                    *total += count;
                }
                if let Some(out) = &mut csv {
                    use solvane_areas::places::out_at;
                    writeln!(
                        out,
                        "{},{},{},{},{kind},{},{},{count},{first:?},{},{}",
                        h.id,
                        h.at[0],
                        h.at[1],
                        h.region,
                        h.recipe,
                        h.level,
                        out_at(&h.active, 12., Default::default()),
                        out_at(&h.active, 0., Default::default())
                    )
                    .unwrap();
                }
            }
        }
    }
    pockets_have_residents_and_quiet_spaces(&c, &settled);
    // Check the final population independently of the cell index. This
    // also catches omissions where two homes straddle a region boundary.
    let gap = |p: [f32; 2]| guide.life().regions.get(&c.map.regions[c.region_index(p[0], p[1])].id).map_or(FACTION_GAP_M, |r| r.faction_gap());
    for (i, &(at, recipe)) in homes.iter().enumerate() {
        let territory =
            Population::territory(guide.life().habitats[&recipe.id].territory_m);
        for &(other, neighbour) in &homes[..i] {
            let d = solvane_areas::world::dist(at, other);
            assert!(d >= GROUP_GAP_M, "overlap at {at:?} and {other:?}");
            if recipe.id == neighbour.id {
                assert!(d >= territory, "{} territory at {at:?}", recipe.id);
            }
            if d < gap(at).min(gap(other)) {
                if let (Some(a), Some(b)) = (&recipe.faction, &neighbour.faction) {
                    assert!(!enemies(a, b) && !enemies(b, a), "{a} and {b} near {at:?}");
                }
            }
        }
    }
    let centers: Vec<_> = homes.iter().map(|(at, _)| *at).collect();
    let spread = solvane_areas::places::spacing_spread(&centers);
    assert!(
        spread > 0.25,
        "uniform wilderness spacing (spread={spread:.3})"
    );
    if let Some(out) = &mut csv {
        out.flush().unwrap();
    }
    eprintln!("{} groups including {dens} sheltered groups. Mob slots by setting {totals:?} and by region {regions:?}",ids.len());
    assert!(dens > 0 && totals.windows(2).all(|p| p[1] > p[0]));
}

#[test]
#[ignore = "slow: surveys real terrain and fixed camps twice for deterministic treasure"]
fn wilderness_treasure() {
    use solvane_areas::overland_cells::sheltered_floor;
    use solvane_game::dungeon::delves::treasure::survey;

    let rules = Box::leak(Box::new(Rules::load(root().join("../data")).unwrap()));
    let land = prepare_land(rules).unwrap();
    let c = &land.continent;
    let plans = &land.built.camp_plans;
    let generate = || {
        survey(
            c,
            &land.overland_guidelines,
            &land.camps,
            plans,
            rules,
            &root().join("../data/world/treasure.json"),
        )
        .unwrap()
    };
    let caches = generate();
    let mut report = engine::env::path("SOLVANE_TREASURE_REPORT").map(|path| BufWriter::new(std::fs::File::create(path).unwrap()));
    if let Some(out) = &mut report {
        writeln!(out, "x,z,floor_y,site,region,required_level,base,rarity,aspect").unwrap();
    }
    let repeat = generate();
    assert_eq!(repeat.len(), caches.len());
    let mut ids = BTreeSet::new();
    let mut kinds = BTreeMap::new();
    for (a, b) in caches.iter().zip(&repeat) {
        assert_eq!(a.id, b.id);
        assert!(ids.insert(&a.id));
        assert_eq!(a.at, b.at);
        assert_eq!(a.reward, b.reward);
        let gear = a.reward.gear().unwrap();
        let aspect = rules.item_aspect(gear);
        assert!(aspect.is_some_and(|a| a.treasure_weight.is_some()) || gear.good());
        let kind = a.id.split('/').nth(2).unwrap();
        let [x, y, z] = a.at;
        if let Some(out) = &mut report {
            let region = &c.map.regions[c.region_index(x, z)];
            writeln!(
                out, "{x:.2},{z:.2},{y:.2},{kind},{},{},{},{:?},{}",
                region.id, gear.required_level, gear.base, gear.rarity, aspect.map_or("", |a| a.id.as_str()),
            ).unwrap();
        }
        assert_eq!(y, c.height(x, z));
        assert!(c.water_level(x, z).is_none_or(|w| w < y));
        if matches!(kind, "cave" | "tunnel") {
            assert!(sheltered_floor(c, [x, z]));
        }
        let count = kinds.entry(kind).or_insert(0);
        if *count == 0 {
            eprintln!("{kind} sample {:?} {}", a.at, a.reward.name());
        }
        *count += 1;
    }
    if let Some(mut out) = report {
        out.flush().unwrap();
    }
    eprintln!("{} wilderness chests {kinds:?}", caches.len());
    assert!(kinds.contains_key("camp"));
    assert!(kinds.contains_key("cave"));
    assert!(kinds
        .keys()
        .any(|k| !matches!(*k, "camp" | "cave" | "tunnel")));
}

/// Somebody who stays where they live. A patrol passing through does not
/// guarantee that travellers will meet a resident on a return visit.
struct Home {
    at: [f32; 2],
    noon: bool,
    creatures: Vec<String>,
}

/// Counts who lives in the habitat pockets, including sleepers, at the
/// normal density: enough of them have somebody, and enough are quiet.
fn pockets_have_residents_and_quiet_spaces(c: &solvane_areas::continent::Continent, homes: &[Home]) {
    let pockets = &c.habitat_pockets.as_ref().unwrap().pockets;
    let mut regions = BTreeMap::new();
    let mut kinds = BTreeMap::new();
    let mut residents = BTreeSet::new();
    let mut occupied = 0;
    let mut daylight = 0;
    for p in pockets {
        let home = homes.iter().find(|h| {
            let (x, z) = p.to_local(h.at[0], h.at[1]);
            if let Some(width) = p.width_m {
                z.abs() < p.radius_m * 0.5 && (x - p.cut_centerline_x(z)).abs() < width * 0.5
            } else {
                x.hypot(z) <= p.radius_m
            }
        });
        if let Some(h) = home {
            residents.extend(&h.creatures);
            occupied += 1;
            daylight += usize::from(h.noon);
        }
        for tally in [
            regions.entry(&p.region).or_insert((0, 0)),
            kinds.entry(&p.kind).or_insert((0, 0)),
        ] {
            tally.0 += usize::from(home.is_some());
            tally.1 += 1;
        }
    }
    let count = pockets.len();
    eprintln!(
        "{occupied}/{count} pockets occupied ({daylight} at noon), {} resident kinds. By region {regions:?}, by kind {kinds:?}",
        residents.len()
    );
    // Broad bounds allow the terrain and neighbouring story sites to evolve.
    assert!(occupied * 3 >= count && occupied * 5 < count * 4);
    assert!(daylight * 4 >= count && residents.len() >= 30);
    assert!(kinds.values().filter(|(n, _)| *n > 0).count() >= 12);
    for (region, (n, sites)) in regions {
        if sites >= 20 {
            assert!(n * 8 >= sites && n < sites, "{region}: {n} of {sites}");
        }
    }
}

/// Arnd (2026-12-20): no camp stands and no walk passes near the Circle
/// of Nations, its embassies or the Athenaeum.
fn no_camp_by_the_circle(
    camps: &[solvane_game::encounters::Camp],
    c: &solvane_areas::continent::Continent,
) {
    let near_circle = |p: [f32; 2]| c.embassy_clearance(p[0], p[1], EMBASSY_M - 1.);
    for camp in camps {
        // The Underways run beneath Cinderwick's streets, and the Circle with them.
        // The Palace of the Thirteenth Hour hangs far above both.
        let ground = c.height(camp.at[0], camp.at[1]);
        if camp.y.is_some_and(|y| y < ground - 6. || y > ground + 50.) {
            continue;
        }
        let route = camp.patrol.iter().flat_map(|p| &p.route);
        let mut walk = route.map(|q| [camp.at[0] + q[0], camp.at[1] + q[1]]);
        assert!(
            !near_circle(camp.at) && !walk.any(near_circle),
            "{} stands or walks by the Circle of Nations",
            camp.id
        );
    }
}
