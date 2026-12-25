//! Permanent stations are independent of who happens to be on patrol.
//! Every foot, including the instrument plinth, belongs to the camp plan.
use super::layout::{Burn, Foot, Layout};
use super::{war_camp, CampPlan};
use engine::prelude::*;
use solvane_areas::world::{Outpost, Place as MapPlace, WorldMap};
use solvane_base::flat::{self, Frame};
use solvane_rules::quests::{Person, QuestBook};

pub(super) fn stations<'a>(
    map: &'a WorldMap,
    ground: impl Fn(f32, f32) -> f32 + 'a,
) -> impl Iterator<Item = CampPlan> + 'a {
    map.places.iter().filter_map(move |p| {
        let kind = p.outpost?;
        let yaw = station_yaw(map, p, kind);
        Some(station(kind, p.at, yaw, &ground))
    })
}

/// Survey tents straddle the approach. A garrison instead gathers on the
/// open side, clear of every turning.
fn station_yaw(map: &WorldMap, p: &MapPlace, kind: Outpost) -> f32 {
    if kind.at_war() {
        return kind
            .foe_of(p, &map.places)
            .map_or(0.0, |q| flat::yaw_to(p.at, q.at));
    }
    let mut roads: Vec<_> = crate::towns::road_dirs(map, p, 18.)
        .into_iter()
        .map(|a| (90. - a.to_degrees() as f32).rem_euclid(360.))
        .collect();
    match kind {
        Outpost::Survey => roads.first().map_or(0., |a| a + 180.),
        _ => crate::life_camps::watch_yaw(&mut roads, 0.),
    }
}

pub(super) const SKY: &str = "__armillary";
pub(super) const FLAME: &str = "__signal";

/// How deep a station's things stand in the ground (m).
const SINK_M: f32 = 0.045;

/// Where a camp's people stand, in its own metres, and the way they face
/// (degrees from the camp): in front of what they work with, their backs
/// to it, off the road that comes in along the middle.
const SURVEY_POSTS: &[(&str, [f32; 2], f32)] = &[
    ("instrument", [5.4, 1.6], -110.),
    ("stores", [-5.2, 5.4], 135.),
    ("fire", [-3.6, -4.6], 40.),
];

/// The named people of the camp at `place`: feet (x, z) and the plan yaw
/// (radians from east) each faces.
pub(crate) fn keepers(
    map: &WorldMap,
    book: &QuestBook,
    place: &MapPlace,
) -> Result<Vec<(Person, [f64; 3])>, String> {
    let kind = place
        .outpost
        .ok_or_else(|| format!("{} is no camp", place.id))?;
    let posts = match kind {
        Outpost::Survey => SURVEY_POSTS,
        Outpost::FireWatch => &[],
        _ => war_camp::POSTS,
    };
    let frame = Frame::new(place.at, station_yaw(map, place, kind));
    let mut taken = std::collections::BTreeSet::new();
    book.people_of(&place.id)
        .map(|p| {
            let post = p
                .camp()
                .and_then(|id| posts.iter().find(|(name, ..)| *name == id));
            let (name, at, turn) = post.ok_or_else(|| {
                format!("quests.json: {} has no {} at {}", p.id, p.post, place.id)
            })?;
            if !taken.insert(name) {
                return Err(format!("quests.json: two keepers at {}/{name}", place.id));
            }
            let [x, z] = frame.to_world(*at);
            let yaw = 90. - (station_yaw(map, place, kind) + turn);
            Ok((p.clone(), [x.into(), z.into(), f64::from(yaw).to_radians()]))
        })
        .collect()
}

/// Everyone who stands at a camp, on the ground: the host knows them from
/// the start, whoever comes there first.
pub(crate) fn everyone(
    map: &WorldMap,
    book: &QuestBook,
    ground: impl Fn(f32, f32) -> f32,
) -> Result<Vec<(String, [f32; 3])>, String> {
    let mut all = vec![];
    for place in map.places.iter().filter(|p| p.outpost.is_some()) {
        all.extend(
            keepers(map, book, place)?
                .into_iter()
                .map(|(p, [x, z, _])| {
                    let [x, z] = [x as f32, z as f32];
                    (p.id, [x, ground(x, z), z])
                }),
        );
    }
    Ok(all)
}

fn station(kind: Outpost, at: [f32; 2], yaw: f32, ground: &dyn Fn(f32, f32) -> f32) -> CampPlan {
    match kind {
        Outpost::BloodFangWarCamp => return war_camp::blood_fang(at, yaw, ground),
        Outpost::IronTuskWarCamp => return war_camp::iron_tusk(at, yaw, ground),
        Outpost::YeomanryWarCamp => return war_camp::yeomanry(at, yaw, ground),
        Outpost::BanditWarCamp => return war_camp::bandits(at, yaw, ground),
        Outpost::DawnwardenWarCamp => return war_camp::dawnwarden(at, yaw, ground),
        Outpost::OssuaryWarCamp => return war_camp::ossuary(at, yaw, ground),
        Outpost::VanguardWarCamp => return war_camp::vanguard(at, yaw, ground),
        Outpost::FangWarCamp => return war_camp::fang(at, yaw, ground),
        Outpost::ThaneWarCamp => return war_camp::thanes(at, yaw, ground),
        Outpost::BroodWarCamp => return war_camp::broods(at, yaw, ground),
        Outpost::Survey | Outpost::FireWatch => {}
    }
    let survey = kind == Outpost::Survey;
    let dye = if survey {
        rgb(64, 118, 173)
    } else {
        rgb(166, 65, 28)
    };
    let mut camp = Layout::new(at, yaw, ground);
    let mut put = |key: &'static str, lx, lz, turn, radius: f64, height: f64| -> Foot {
        let foot = camp.put_sunk(key, [lx, lz], turn, SINK_M, |p| match key {
            "wall_tent" | "camp_banner" | "tent_canvas" => p.with_tint(dye),
            _ => p,
        });
        camp.solid(foot, radius, height);
        camp.trod(foot, radius + 1.6);
        foot
    };
    put("wall_tent", -11., -5., 78., 2.38, 2.8);
    put("supply_crates", -7., -8., 12., 0.88, 1.4);
    put("tent_canvas", -11., 1., 95., 1.36, 1.42);
    put("camp_banner", -6.4, -11., 180., 0.32, 2.7);
    put("firewood_heap", -9., -10.5, 35., 1.04, 0.96);
    let fire = put("campfire_ring", -6., -3.5, 0., 0.78, 0.85);
    let mut signal = None;
    if survey {
        // The coastal road ends here. Put the observatory across the
        // square from the chart tent, leaving the sight line to the sea.
        put(SKY, 8., 0., -43., 1.33, 4.1);
        put("tent_canvas", 10., -7., -68., 1.36, 1.42);
        put("supply_crates", 7., -5., -12., 0.88, 1.4);
        put("camp_banner", 6.4, -11., 180., 0.32, 2.7);
        put("wall_tent", 6., 8., 215., 2.38, 2.8);
        put("caravan_cart", -8., 7., 132., 1.9, 2.);
    } else {
        put("watchtower", -11., 7., 180., 1.9, 6.5);
        for x in [-12., -8.] {
            put("stake_palisade", x, 11., 90., 1.46, 1.8);
        }
        let pos = put(FLAME, -6., 4.5, 0., 1.28, 4.55);
        signal = Some(pos);
    }
    camp.fire(
        fire.over(0.28 - SINK_M),
        Burn {
            flame: 0.36,
            smoke: 0.31,
            intensity: 6.,
            range: 10.,
        },
    );
    if let Some(signal) = signal {
        camp.fire(
            signal.over(4.25 - SINK_M),
            Burn {
                flame: 0.87,
                smoke: 0.7,
                intensity: 12.,
                range: 17.,
            },
        );
    }
    camp.done(18., 18.)
}

#[test]
fn stations_keep_the_routes_and_arrival_point_clear() {
    let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
    let plans: Vec<_> = stations(&map, |x, z| x * 0.2 + z * 0.1).collect();
    for key in [SKY, FLAME] {
        assert!(plans.iter().any(|p| p.props.iter().any(|q| q.key == key)));
    }
    let mut overlaps = Vec::new();
    for p in plans {
        // (Rugs and bones are walked over.)
        assert!(p.props.len() >= p.solids.len());
        for (i, s) in p.solids.iter().enumerate() {
            let [x, y, z] = s.foot.map(|v| v as f32);
            assert_eq!(y, x * 0.2 + z * 0.1);
            let d = flat::dist(s.foot, p.centre);
            assert!(d > s.radius + 4. && d + s.radius < p.own_radius);
            for road in &map.roads {
                let clear = solvane_areas::world::polyline_distance(&road.line, [x, z], false)
                    - road.width_m * 0.5;
                assert!(clear > s.radius as f32 + 0.65, "thing {} on {}", i, road.id);
            }
            for (k, other) in p.solids[..i].iter().enumerate() {
                let gap = flat::dist(s.foot, other.foot) - s.radius - other.radius;
                if gap <= 0.0 {
                    overlaps.push(format!("things {k} and {i} at {:?}: {gap:.2}", p.centre));
                }
            }
        }
    }
    assert!(overlaps.is_empty(), "{overlaps:#?}");
}

#[test]
fn the_people_of_a_camp_stand_clear_of_its_things() {
    let map = WorldMap::load(solvane_base::repo::data(), "veridia").unwrap();
    let book = solvane_rules::quests::QuestBook::load(
        &solvane_base::repo::data().join("world/veridia/quests.json"),
        solvane_rules::test_rules(),
    )
    .unwrap();
    let (plans, folk) = (
        stations(&map, |_, _| 0.).collect::<Vec<_>>(),
        everyone(&map, &book, |_, _| 0.).unwrap(),
    );
    for id in ["ilse_quill", "bram_ledger", "odile_marrow"] {
        assert!(folk.iter().any(|(p, _)| p == id), "{id}");
    }
    for (id, feet) in &folk {
        let feet = feet.map(f64::from);
        let camp = plans
            .iter()
            .min_by(|a, b| flat::dist(feet, a.centre).total_cmp(&flat::dist(feet, b.centre)))
            .unwrap();
        for (i, s) in camp.solids.iter().enumerate() {
            let room = flat::dist(feet, s.foot) - s.radius;
            assert!(room > 0.7, "{id} stands {room:.2} m from thing {i}");
        }
        for (other, at) in &folk {
            assert!(
                other == id || flat::dist(feet, at.map(f64::from)) > 4.,
                "{id} crowds {other}"
            );
        }
    }
}
