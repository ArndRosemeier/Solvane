//! Permanent stations are independent of who happens to be on patrol.
//! Every foot, including the instrument plinth, belongs to the camp plan.
use super::{camp_world, CampFire, CampPlan, CampProp, CampSolid};
use engine::prelude::*;
use solvane_areas::world::{Outpost, WorldMap};

pub(super) fn stations<'a>(
    map: &'a WorldMap,
    ground: impl Fn(f32, f32) -> f32 + 'a,
) -> impl Iterator<Item = CampPlan> + 'a {
    map.places.iter().filter_map(move |p| {
        let kind = p.outpost?;
        // Survey tents straddle the approach. A garrison instead
        // gathers on the open side, clear of every turning.
        let mut roads: Vec<_> = crate::towns::road_dirs(map, p, 18.)
            .into_iter()
            .map(|a| (90. - a.to_degrees() as f32).rem_euclid(360.))
            .collect();
        let yaw = match kind {
            Outpost::Survey => roads.first().map_or(0., |a| a + 180.),
            Outpost::FireWatch => crate::life_camps::watch_yaw(&mut roads, 0.),
        };
        Some(station(kind, p.at, yaw, &ground))
    })
}

pub(super) const SKY: &str = "__armillary";
pub(super) const FLAME: &str = "__signal";

fn station(kind: Outpost, at: [f32; 2], yaw: f32, ground: &dyn Fn(f32, f32) -> f32) -> CampPlan {
    let survey = kind == Outpost::Survey;
    let dye = if survey {
        rgb(64, 118, 173)
    } else {
        rgb(166, 65, 28)
    };
    let mut props = Vec::new();
    let mut solids = Vec::new();
    let mut trodden = Vec::new();
    let mut fires = Vec::new();
    let mut put = |key: &'static str, lx, lz, turn, radius: f64, height: f64| {
        let (x, z) = camp_world(at, yaw, lx, lz);
        let y = ground(x, z);
        let mut place = Place::new(x, y - 0.045, z).with_yaw_deg(yaw + turn);
        if matches!(key, "wall_tent" | "camp_banner" | "tent_canvas") {
            place = place.with_tint(dye);
        }
        props.push(CampProp { key, place });
        solids.push(CampSolid {
            foot: [x as f64, y as f64, z as f64],
            radius,
            height,
        });
        trodden.push([x as f64, z as f64, radius + 1.6]);
        place.position
    };
    put("wall_tent", -11., -5., 78., 2.38, 2.8);
    put("supply_crates", -7., -8., 12., 0.88, 1.4);
    put("tent_canvas", -11., 1., 95., 1.36, 1.42);
    put("camp_banner", -6.4, -11., 180., 0.32, 2.7);
    put("firewood_heap", -9., -10.5, 35., 1.04, 0.96);
    let fire = put("campfire_ring", -6., -3.5, 0., 0.78, 0.85);
    fires.push(CampFire {
        pos: fire + Vec3::Y * 0.28,
        flames: true,
        flame_scale: 0.36,
        smoke_scale: 0.31,
        intensity: 6.,
        range: 10.,
    });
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
        fires.push(CampFire {
            pos: pos + Vec3::Y * 4.25,
            flames: true,
            flame_scale: 0.87,
            smoke_scale: 0.7,
            intensity: 12.,
            range: 17.,
        });
    }
    CampPlan {
        centre: at.map(f64::from),
        radius: 18.,
        own_radius: 18.,
        spots: Vec::new(),
        trodden,
        mud: 0.,
        fires,
        solids,
        props,
        bivouac: None,
    }
}

#[test]
fn stations_keep_the_routes_and_arrival_point_clear() {
    let map = WorldMap::load(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data"),
        "veridia",
    )
    .unwrap();
    let plans: Vec<_> = stations(&map, |x, z| x * 0.2 + z * 0.1).collect();
    for key in [SKY, FLAME] {
        assert!(plans.iter().any(|p| p.props.iter().any(|q| q.key == key)));
    }
    for p in plans {
        assert_eq!(p.props.len(), p.solids.len());
        for (i, s) in p.solids.iter().enumerate() {
            let [x, y, z] = s.foot.map(|v| v as f32);
            assert_eq!(y, x * 0.2 + z * 0.1);
            let d = (s.foot[0] - p.centre[0]).hypot(s.foot[2] - p.centre[1]);
            assert!(d > s.radius + 4. && d + s.radius < p.own_radius);
            for road in &map.roads {
                let clear = solvane_areas::world::polyline_distance(&road.line, [x, z], false)
                    - road.width_m * 0.5;
                assert!(
                    clear > s.radius as f32 + 0.65,
                    "{} on {}",
                    p.props[i].key,
                    road.id
                );
            }
            for other in &p.solids[..i] {
                assert!(
                    (s.foot[0] - other.foot[0]).hypot(s.foot[2] - other.foot[2])
                        > s.radius + other.radius
                );
            }
        }
    }
}
