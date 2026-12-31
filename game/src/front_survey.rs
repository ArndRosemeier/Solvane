//! Who walks where on the real land, over every fixed camp and every cell of the wilderness at its
//! fullest: nobody else on the ground of a war, and nobody on their way into land far below them.
use super::{prepare_land, root, Population, Rules};
use solvane_areas::fronts::Front;
use solvane_areas::life::{along, land_level};
use solvane_areas::overland_cells::{overland_cell, CellPlanner};
use solvane_game::ambient::CritterLand;
use solvane_game::life_camps::roam_ring;
use std::collections::BTreeMap;

/// One group of the world: where it is at home, its level, and all the ground it walks.
struct Group {
    id: String,
    at: [f32; 2],
    level: u32,
    ways: Vec<Vec<[f32; 2]>>,
}

impl Group {
    /// Every few metres of its ground.
    fn steps(&self) -> impl Iterator<Item = [f32; 2]> + '_ {
        self.ways.iter().flat_map(|way| way.windows(2).flat_map(|w| along(w[0], w[1])))
    }
}

/// The walk of a patrol, or the round a veteran of a camp would take.
fn ways(at: [f32; 2], route: Option<&[[f32; 2]]>, ring: Vec<[f32; 3]>) -> Vec<Vec<[f32; 2]>> {
    match route {
        Some(route) => vec![route.iter().map(|p| [at[0] + p[0], at[1] + p[1]]).collect()],
        None => {
            let round = ring.iter().chain(ring.first()).map(|p| [p[0], p[2]]).collect();
            std::iter::once(vec![at, at]).chain(ring.iter().map(|p| vec![at, [p[0], p[2]]])).chain([round]).collect()
        }
    }
}

#[test]
#[ignore = "slow: builds the continent and walks every way of every streaming cell"]
fn nobody_else_walks_on_a_war_or_out_of_their_land() {
    let rules = Box::leak(Box::new(Rules::load(root().join("../data")).unwrap()));
    let land = prepare_land(rules).unwrap();
    let (guide, c) = (land.overland_guidelines, land.continent);
    let fronts = Front::load_all(&root().join("../data/world/veridia"), &c.map).unwrap();
    let habitat = CritterLand { area: land.area, continent: c.clone() };
    let levels = |id: &str| rules.creature(id).ok().map(|m| m.levels);
    let enemies = |a: &str, b: &str| rules.faction(a).is_ok_and(|f| f.enemies.iter().any(|e| e == b));
    let roam = &rules.veterans.roam;

    let mut groups: Vec<Group> = (land.camps.iter().filter(|g| g.y.is_none() && !g.id.starts_with("front_")))
        .map(|g| Group {
            id: g.id.clone(),
            at: g.at,
            level: g.mobs.iter().map(|m| m.level).min().unwrap_or(0),
            ways: ways(g.at, g.patrol.as_ref().map(|p| &p.route[..]), g.roam.clone()),
        })
        .collect();
    let fixed = groups.len();
    let mut planner = CellPlanner::new(guide.clone(), &c);
    planner.set_population(Population::High);
    let [x, z, r, b] = c.map.bounds;
    let ((left, top), (right, bottom)) = (overland_cell(x, z), overland_cell(r, b));
    for (cx, cz) in (top..=bottom).flat_map(|cz| (left..=right).map(move |cx| (cx, cz))) {
        for h in planner.eval_cell(cx, cz, &c, &habitat, &levels, &enemies) {
            let own = guide.field().rounds(&c, h.level, h.at, h.faction.as_deref());
            let ring = if h.patrol.is_none() { roam_ring(&c, h.at, h.seed, roam, &own) } else { vec![] };
            groups.push(Group {
                at: h.at,
                level: h.level,
                ways: ways(h.at, h.patrol.as_ref().map(|(route, _)| &route[..]), ring),
                id: h.id,
            });
        }
    }

    let mut on_fronts = BTreeMap::<&str, Vec<&Group>>::new();
    let mut too_strong = vec![];
    for g in &groups {
        for f in &fronts {
            if g.steps().any(|p| f.holds(p)) {
                on_fronts.entry(&f.id).or_default().push(g);
            }
        }
        // (A den of the story may be far above its land. The boss that goes round a start town, a
        // `roamer` of `starter_rings.json`, is meant to be met by those below it.)
        let takes = |p: [f32; 2]| guide.field().takes(&c, g.level, p);
        let bound = takes(g.at) && !g.id.contains("_roamer_");
        if let Some(p) = g.steps().find(|&p| bound && !takes(p)) {
            too_strong.push(format!("{} of level {} at {:.0?} walks to {p:.0?}, land of level {}", g.id, g.level, g.at, land_level(guide.field(), &c, p)));
        }
    }
    println!("{} groups, {fixed} of them fixed", groups.len());
    let mut outsiders = 0;
    for f in &fronts {
        let there = on_fronts.remove(&f.id[..]).unwrap_or_default();
        println!("{} ({:?}): {} outsiders", f.id, f.levels, there.len());
        for g in &there {
            println!("    {} of level {} at {:.0?}", g.id, g.level, g.at);
        }
        outsiders += there.len();
    }
    println!("{} groups walk out of their land:\n    {}", too_strong.len(), too_strong.join("\n    "));
    let mut out_of_place = vec![];
    for f in &fronts {
        for w in &f.works {
            let level_at = |p| land_level(guide.field(), &c, p);
            if !guide.field().takes_work(&c, f, w.at, guide.life().starters.width_m()) {
                out_of_place.push(format!("{} {:?} at {:.0?}: camps on land of {:?}, this on {}", f.id, w.kind, w.at, f.at.map(level_at), level_at(w.at)));
            }
        }
    }
    println!("{} works of a war stand on other land than its camps, or among newcomers:\n    {}", out_of_place.len(), out_of_place.join("\n    "));
    assert_eq!((outsiders, too_strong.len(), out_of_place.len()), (0, 0, 0));
}
