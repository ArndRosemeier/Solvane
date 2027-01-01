//! Underways camps have fixed levels, shared by every route and entrance.

/// The single keeper on the shelf carries the outlet key.
pub const UNDERWAYS_GUARD: &str = "underways_guard";

#[cfg(test)]
mod tests {
    use super::UNDERWAYS_GUARD;
    
    use crate::dungeon::underways::cheese::{BUNG_AT, KING_AT, RING_AT, WHEEL_AT};
    use crate::dungeon::underways::ID;
    use crate::encounters::{Camp, CreatureLooks, EncountersFile};
    use crate::host::{Host, Kit, OpenGround};
    use crate::space::{cover_hides, eye};
    use solvane_areas::dungeon::{PieceKind, Warren};
    use solvane_rules::{
        fight::{Pos, Space},
        world_rules::AggroInput,
    };
    use std::sync::Arc;

    const HUNT: &str = "escaped_apprentice";

    fn setup() -> (Arc<Warren>, Vec<Camp>) {
        let data = solvane_base::repo::data();
        let w = Arc::new(Warren::load(&data.join("dungeons"), ID).unwrap());
        let book = EncountersFile::load(&data.join("encounters.json")).unwrap();
        let mut looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        crate::humanoids::HumanoidSpec::load(data).unwrap().register(&mut looks);
        let camps = book.dungeon_camps(&w, solvane_rules::test_rules(), &looks).unwrap();
        (w, camps)
    }

    #[test]
    fn underways_key_and_hunt_each_have_one_fixed_home() {
        let data = solvane_base::repo::data();
        let book = EncountersFile::load(&data.join("encounters.json")).unwrap();
        // The streaming catalogue keeps only the first camp of each id.
        // Neither quest may depend on load order or an overland population roll.
        for (id, kind) in [(UNDERWAYS_GUARD, "shaft_rat"), (HUNT, HUNT)] {
            let mut homes = book
                .maps
                .iter()
                .flat_map(|(map, source)| source.camps.iter().map(move |camp| (map, camp)))
                .filter(|(_, camp)| camp.id == id);
            let (map, camp) = homes.next().expect("missing fixed encounter");
            assert!(homes.next().is_none(), "duplicate camp {id}");
            assert_eq!(map, ID);
            assert!(camp.y.is_some(), "{id} must be underground");
            assert_eq!(camp.mobs.len(), 1);
            assert_eq!(camp.mobs[0].creature, kind);
            assert_eq!(camp.mobs[0].level, 4);
        }
    }

    /// Forty metres of passage without a creature read as an abandoned
    /// place. The ways kept quiet on purpose are named here.
    #[test]
    fn underways_has_somebody_along_every_long_passage() {
        use engine::prelude::Vec3;
        // (Nobody has a home on the den's stairs: the thieves come through on their rounds. The
        // watermen's way is a secret with somebody in its middle, the fitters' crawl one whose
        // reward is the quiet.)
        const QUIET: &[&str] = &[
            "runoff", "maintenance", "overflow", "barrel_ramp", "den_steps", "watermens_walk", "watermens_way", "fitters_crawl",
        ];
        let (w, camps) = setup();
        let mobs: usize = camps.iter().map(|c| c.mobs.len()).sum();
        let mut empty = Vec::new();
        let mut length = 0.;
        for piece in &w.file().pieces {
            let PieceKind::Tunnel { points, .. } = &piece.kind else { continue };
            let line: Vec<_> = points.iter().map(|&p| Vec3::from(p)).collect();
            let run: f32 = line.windows(2).map(|s| s[0].distance(s[1])).sum();
            length += run;
            let lives_here = |c: &Camp| {
                let ([x, z], y) = c.home(0);
                let home = Vec3::from([x, y.unwrap(), z]);
                line.windows(2).any(|s| {
                    let along = s[1] - s[0];
                    let t = (home - s[0]).dot(along) / along.length_squared();
                    home.distance(s[0] + along * t.clamp(0., 1.)) < 3.
                })
            };
            if run > 40. && !QUIET.contains(&piece.id.as_str()) && !camps.iter().any(lives_here) {
                empty.push(piece.id.as_str());
            }
        }
        assert!(empty.is_empty(), "nobody in {empty:?}");
        assert!(length / (mobs as f32) < 50., "{mobs} creatures on {length:.0} m");
    }

    /// Whoever walks from the market grate to the inn passes the cooperage and the casks, where the
    /// thieves come out. Everybody else of the den stays behind its door and its false wall.
    #[test]
    fn only_one_round_of_the_ale_thieves_crosses_the_way_to_the_inn() {
        let (w, camps) = setup();
        let crew: Vec<&Camp> = camps.iter().filter(|c| c.crew.as_ref().is_some_and(|p| p.crew == "ale_thieves")).collect();
        assert_eq!(crew.len(), 5, "home and four rounds");
        let data = solvane_base::repo::data();
        let file = &EncountersFile::load(&data.join("encounters.json")).unwrap().maps[ID];
        let thieves = file.crews.iter().find(|c| c.id == "ale_thieves").unwrap();
        let out: Vec<&str> = (thieves.pairs.iter())
            .filter(|p| p.round.iter().any(|&[x, y, z]| {
                let piece = w.file().pieces.iter().find(|p| p.id == "cooperage").unwrap();
                let PieceKind::Chamber { at, size, .. } = &piece.kind else { panic!() };
                (x - at[0]).abs() < size[0] && (z - at[2]).abs() < size[2] && (y - at[1]).abs() < 2.
            }))
            .map(|p| p.id.as_str())
            .collect();
        assert_eq!(out, ["casks"]);
        // Every point of every round has a floor.
        for p in file.crews.iter().flat_map(|c| &c.pairs) {
            for &[x, y, z] in &p.round {
                let floor = w.dry_floor_below([x, y + 1.5, z], 3.).unwrap_or_else(|| panic!("{} at {x}, {z}", p.id));
                assert!((floor - y).abs() < 0.5, "{} at {x}, {z}: {floor} for {y}", p.id);
            }
        }
    }

    /// Whoever wakes with the water lies where it comes: on a quay that is dry at low water.
    #[test]
    #[ignore = "slow: reads the Underways whole, near 100 ms"]
    fn the_drowned_watch_lies_where_high_water_comes() {
        let (w, camps) = setup();
        let quays: Vec<_> = camps.iter().filter(|c| c.nest.as_ref().is_some_and(|n| n.by_water)).map(|c| (&c.id, c.home(0))).collect();
        assert_eq!(quays.len(), 7);
        let h = w.high_water().unwrap();
        for (when, wet) in [(h.every_s - h.lasts_s / 2., true), (1., false)] {
            w.set_water_clock(when);
            for (id, ([x, z], y)) in &quays {
                assert_eq!(w.flooded_at([*x, y.unwrap(), *z]), wet, "{id}");
            }
        }
    }

    /// The dead of the canals are no fish: they turn on whoever walks up to them on dry stone.
    #[test]
    fn the_city_watch_notices_whoever_walks_onto_its_bridges() {
        let (w, camps) = setup();
        let floor_at = camp_floor(&w);
        let ours = |c: &&Camp| c.nest.is_none() && c.mobs.iter().any(|m| m.creature.starts_with("uw_bridge") || m.creature == "uw_quay_watch");
        let posts: Vec<_> = camps.iter().filter(ours).collect();
        assert_eq!(posts.len(), 5);
        for camp in posts {
            let ([x, z], y) = camp.home(0);
            let mut host = Host::new(solvane_rules::test_rules(), Cave(w.clone()), "Cinderwick", vec![]);
            host.spawn_camps(vec![camp.clone()], &floor_at).unwrap();
            let kit = Kit::new("warrior", "human", camp.mobs[0].level);
            host.join_as("Ava", kit, [x, y.unwrap(), z + 1.5], 0.).unwrap();
            host.tick();
            assert!(host.mobs().all(|m| host.fight().unit(m.unit).engaged()), "{}", camp.id);
        }
    }

    /// The rat king's people keep to their own hole: whoever walks one of the quiet ways, or does the
    /// cheese errand, is out of reach and out of sight of every round and every nest of theirs.
    #[test]
    fn the_kings_rats_keep_off_the_quiet_ways() {
        use engine::prelude::Vec3;
        const WAYS: [&str; 6] = ["runoff", "low_channel", "shelf", "maintenance", "overflow", "barrel_ramp"];
        let (w, camps) = setup();
        let data = solvane_base::repo::data();
        let file = &EncountersFile::load(&data.join("encounters.json")).unwrap().maps[ID];
        let rats = file.crews.iter().find(|c| c.id == "kings_rats").unwrap();
        let mut places: Vec<[f32; 3]> = rats.pairs.iter().flat_map(|p| p.round.iter().copied()).collect();
        places.extend(camps.iter().filter(|c| c.nest.is_some()).map(|c| {
            let ([x, z], y) = c.home(0);
            [x, y.unwrap(), z]
        }));
        assert!(places.len() > 15);
        let cave = Cave(w.clone());
        for id in WAYS {
            let piece = w.file().pieces.iter().find(|p| p.id == id).unwrap();
            let PieceKind::Tunnel { points, .. } = &piece.kind else { panic!("{id}") };
            for s in points.windows(2) {
                let [a, b] = [Vec3::from(s[0]), Vec3::from(s[1])];
                for i in 0..=(a.distance(b) / 2.).ceil() as usize {
                    let p = eye(a.lerp(b, (2. * i as f32 / a.distance(b)).min(1.)).to_array());
                    for &at in &places {
                        let near = OpenGround.distance(at, p.to_array());
                        assert!(near > 16. || !cave.sees(eye(at).to_array(), p.to_array()), "{at:?} sees {id} at {p}");
                    }
                }
            }
        }
    }

    struct Cave(Arc<Warren>);

    impl Space for Cave {
        fn distance(&self, a: Pos, b: Pos) -> f32 {
            OpenGround.distance(a, b)
        }

        fn sees(&self, a: Pos, b: Pos) -> bool {
            !cover_hides(a, b, |p, q| !self.0.clear_line(p.to_array(), q.to_array()))
        }
    }

    #[test]
    fn underways_districts_keep_their_level_bands_and_named_fights() {
        let (w, camps) = setup();
        let rules = solvane_rules::test_rules();
        let book = rules.bestiary.dungeons.iter().find(|d| d.id == ID).unwrap();
        let wings = &w.file().wings;
        assert_eq!(book.wings.len(), wings.len());
        let mut bands = vec![(u32::MAX, 0); wings.len()];
        let mut named = std::collections::BTreeSet::new();
        for camp in camps {
            for (i, mob) in camp.mobs.iter().enumerate() {
                let ([x, z], y) = camp.home(i);
                let feet = [x, y.unwrap(), z];
                let idx = w
                    .wing_index(eye(feet).to_array())
                    .unwrap_or_else(|| panic!("{} has no wing", camp.id));
                if idx < 2 {
                    // Dilly Hoop is at home among her crew.
                    if let Some(boss) = rules.boss(&mob.creature).ok().filter(|_| camp.crew.is_some()) {
                        assert_eq!(boss.place, wings[idx].name);
                        assert!(named.insert(boss.id.as_str()));
                    }
                    continue;
                }
                let wing = &wings[idx];
                let [lo, hi] = wing.levels;
                assert!(
                    (lo..=hi).contains(&mob.level),
                    "{} in {}",
                    camp.id,
                    wing.name
                );
                bands[idx].0 = bands[idx].0.min(mob.level);
                bands[idx].1 = bands[idx].1.max(mob.level);
                if let Ok(boss) = rules.boss(&mob.creature) {
                    assert_eq!(boss.place, wing.name);
                    assert_eq!(boss.id, camp.id);
                    assert_eq!(camp.mobs.len(), 1);
                    assert!(named.insert(boss.id.as_str()));
                    let sheet = rules.boss_sheet(&boss.id, "normal").unwrap();
                    assert!(sheet.abilities.iter().any(|a| a.dodgeable && a.cast >= 1.5));
                    assert!(!sheet.needs_magic, "{} blocks mundane attacks", boss.id);
                }
            }
        }
        for (i, wing) in wings.iter().enumerate() {
            assert_eq!(book.wings[i].name, wing.name);
            assert_eq!(book.wings[i].levels, wing.levels);
            if i >= 2 {
                assert_eq!([bands[i].0, bands[i].1], wing.levels, "{}", wing.name);
            }
        }
        for boss in &rules.bestiary.bosses {
            if boss.dungeon.as_deref() == Some(ID) {
                assert!(named.contains(boss.id.as_str()), "{} has no home", boss.id);
            }
        }
    }

    // Each pull needs a fresh host, but every camp stands on the same
    // carved floor. Resolve each distinct 3D query once per test.
    fn camp_floor(w: &Warren) -> impl Fn(f32, f32, Option<f32>) -> Result<f32, String> + '_ {
        let floors = std::cell::RefCell::new(std::collections::BTreeMap::new());
        move |x, z, y| {
            let at = [x, y.unwrap() + 2., z];
            floors.borrow_mut().entry(at.map(f32::to_bits))
                .or_insert_with(|| w.dry_floor_below(at, 8.))
                .ok_or_else(|| "wet or unsupported".into())
        }
    }

    #[test]
    #[ignore = "slow: isolates every deep pull in the actual stacked carve"]
    fn underways_ladders_refuges_and_deep_pulls_are_separate() {
        let (w, camps) = setup();
        let floor_at = camp_floor(&w);
        // What lies in a nest, stands as a statue or hangs as a bell is meant to join in when
        // somebody comes close. The rounds pass by others. All the rest are pulls of their own.
        let plain = |c: &Camp| c.nest.is_none() && c.patrol.is_none() && c.mobs.iter().all(|m| m.statue.is_none());
        let mut wrong = vec![];
        let mut check = |feet, target: Option<&Camp>| {
            let mut host = Host::new(solvane_rules::test_rules(), Cave(w.clone()), "Cinderwick", vec![]);
            host.spawn_camps(camps.clone(), &floor_at).unwrap();
            let level = target.map_or(1, |camp| camp.mobs[0].level);
            host.join_as("Ava", Kit::new("warrior", "human", level), feet, 0.)
                .unwrap();
            host.tick();
            let pulled: Vec<_> = host
                .mobs()
                .filter(|m| host.fight().unit(m.unit).engaged() && (target.is_none() || plain(&host.camps()[m.camp])))
                .map(|m| host.camps()[m.camp].id.as_str())
                .collect();
            let expected = target.map_or_else(Vec::new, |c| vec![c.id.as_str(); c.mobs.len()]);
            if pulled != expected {
                wrong.push(format!("from {feet:?}: {pulled:?}, not {expected:?}"));
            }
        };
        let [x, z] = solvane_rules::quests::dives::find("coast/return").unwrap().at;
        let y = w.dry_floor_below([x, -96., z], 5.).unwrap();
        check([x, y + 0.1, z], None);
        for entry in w.town_entries() {
            check(entry.landing(), None);
        }
        // (Not the drive hall: a machine walks its round across it, one alone.)
        for id in [
            "lanterncap",
            "night_market",
            "net_pier",
            "anchors",
            "procession",
            "keeper",
            "watch_turn",
            "heart",
            "tide_shelf",
        ] {
            check(w.chamber_spot(id, [0., 0.]).unwrap().0, None);
        }
        for camp in camps.iter().filter(|c| plain(c)) {
            let ([x, z], y) = camp.home(0);
            let at = [x, y.unwrap(), z];
            if w.wing_index(eye(at).to_array()).unwrap() >= 2 {
                check(at, Some(camp));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn underways_pulls_one_then_two_then_the_keeper() {
        let (w, camps) = setup();
        let floor_at = camp_floor(&w);
        for (start, id, count) in [
            ([-1544., -17.6, 3497.], "underways_scavenger", 1),
            // From the pool, only the nearer rat is inside its 9 m notice
            // radius. Its neighbour must join through underground social aggro.
            ([-1547.95, -22., 3525.9], "underways_spoons", 2),
            ([-1536., -20.8, 3535.3], UNDERWAYS_GUARD, 1),
            // Stop in the dry elbow or turn the corner to take the hunt.
            ([-1540., -22., 3558.], HUNT, 0),
            ([-1548., -22., 3564.], HUNT, 1),
        ] {
            let mut host = Host::new(solvane_rules::test_rules(), Cave(w.clone()), "Cinderwick", vec![]);
            let [x, y, z] = start;
            // (Nobody farther off hears of it.)
            let near = camps.iter().filter(|c| solvane_base::flat::dist(c.at, [x, z]) < 60.).cloned();
            host.spawn_camps(near.collect(), &floor_at).unwrap();
            let floor = w.dry_floor_below([x, y + 1.5, z], 3.).unwrap();
            host.join_as("Ava", Kit::new("warrior", "human", 3), [x, floor, z], 0.)
                .unwrap();
            host.tick();
            let pulled: Vec<_> = host
                .mobs()
                .filter(|m| host.fight().unit(m.unit).engaged())
                .map(|m| host.camps()[m.camp].id.as_str())
                .collect();
            assert_eq!(pulled, vec![id; count], "from {start:?}");
        }
    }

    #[test]
    fn underways_keeps_the_high_route_clear_even_with_a_lantern() {
        let (w, camps) = setup();
        let rules = solvane_rules::test_rules();
        // The host bounds each lunge relative to the camp. Keep that
        // origin at the centre of the clear floor surveyed by areas.
        let hunt = camps.iter().find(|c| c.id == HUNT).unwrap();
        let ([x, _, z], _) = w.chamber_spot("salt_cellar", [0., 0.]).unwrap();
        assert_eq!(hunt.home(0).0, [x, z]);
        let mut homes = Vec::new();
        // (The ale thieves live together behind their door, off every route here. So do the king's
        // rats and their nests in the hole beside the sluices: the next test keeps them there.)
        for camp in camps.iter().filter(|c| c.crew.is_none() && c.nest.is_none()) {
            for (i, mob) in camp.mobs.iter().enumerate() {
                let ([x, z], y) = camp.home(i);
                let y = y.expect("a dungeon camp needs a floor height");
                let floor = w.dry_floor_below([x, y + 2., z], 8.).unwrap();
                assert!((floor - y).abs() < 0.4, "{}", camp.id);
                assert!(w.open([x, floor + 1., z]) > 0.6, "{}", camp.id);
                let rank = rules
                    .creature(&mob.creature)
                    .map(|mob| mob.rank)
                    .unwrap_or_else(|_| rules.boss(&mob.creature).unwrap().rank);
                let radius = rules.aggro_radius(&AggroInput {
                    rank: Some(rank),
                    mob_level: mob.level,
                    player_level: 1,
                    player_lit: true,
                    dark: true,
                    ..Default::default()
                });
                // Nobody calls a guard that stands like a statue but its bell.
                if mob.statue.is_none() {
                    homes.push((camp.id.as_str(), [x, floor, z], radius));
                }
            }
        }
        assert_eq!(
            homes
                .iter()
                .filter(|(_, p, _)| w.wing_index(eye(*p).to_array()).is_some_and(|i| i < 2))
                .count(),
            12,
            "one behind the gnawed hole, five on the first errand and the hunt, six off it: the intake, the drier ways round and the casks; the den of the ale thieves is not counted"
        );
        let social = &rules.ai.social;
        for &(id, at, radius) in &homes {
            for &(other, p, _) in &homes {
                if id != other {
                    assert!(
                        OpenGround.distance(at, p)
                            > social.link_radius.max(social.help_call.radius),
                        "{id} close to {other}"
                    );
                }
            }
            for point in [RING_AT, BUNG_AT, KING_AT, WHEEL_AT] {
                assert!(
                    OpenGround.distance(at, point) > radius + 1.,
                    "{id} covers the approach to {point:?}"
                );
            }
            // Neither optional encounter should pull a visitor to the other.
            // Reserve a metre either side of the safe path, even without
            // accounting for vertical separation or line of sight.
            let other_branch: &[&str] = if id == HUNT {
                &["low_channel", "shelf"]
            } else {
                &["salt_run"]
            };
            for route in [
                "runoff",
                "maintenance",
                "overflow",
                "barrel_ramp",
            ]
            .into_iter()
            .chain(other_branch.iter().copied())
            {
                let piece = w.file().pieces.iter().find(|p| p.id == route).unwrap();
                let PieceKind::Tunnel { points, .. } = &piece.kind else {
                    panic!("{route}")
                };
                for segment in points.windows(2) {
                    let [a, b] = [segment[0], segment[1]];
                    let d = engine::settlement::geom2::dist_sq_point_seg(
                        at[0] as f64,
                        at[2] as f64,
                        a[0] as f64,
                        a[2] as f64,
                        b[0] as f64,
                        b[2] as f64,
                    )
                    .sqrt();
                    if d <= radius as f64 + 1. {
                        // A buried floor can share x/z with the safe path.
                        // Check the whole suspect section against actual cover.
                        let a = engine::prelude::Vec3::from_array(a);
                        let b = engine::prelude::Vec3::from_array(b);
                        let steps = (a.distance(b) * 2.).ceil() as usize;
                        for step in 0..=steps {
                            let p = a.lerp(b, step as f32 / steps as f32).to_array();
                            assert!(
                                OpenGround.distance(at, p) > radius + 1.
                                    || !Cave(w.clone()).sees(at, p),
                                "{id} within reach of {route} at {p:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}
