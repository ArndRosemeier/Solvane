//! Small groups on unused street frontage. Work on the completed plan so
//! no trades, gates, households or existing door IDs have to be reassigned.
use engine::settlement::{
    geom2::{poly_bounds, polys_meet, resample, Poly},
    rng::Rng,
    town::{
        make_building, rect, BuildingKind, Fixture, FixtureKind, RoofCover, StreetKind, TownPlan,
        TownSite, TownStreet,
    },
};
use solvane_areas::world::StreetStyle;
use solvane_base::flat;
const COURT_WIDTH: f64 = 9.6;
mod clearance;
mod layout;
mod links;
use layout::{Layout, Lot};

#[derive(Clone, Copy, Debug)]
pub(super) struct StreetSpan {
    /// Index of the first of the two consecutive buildings carrying the span.
    pub first: usize,
    pub into: [f64; 2],
    pub style: StreetStyle,
}

/// Origin on the kerb, u along it and v into the block.
#[derive(Clone, Copy)]
struct Front {
    x: f64,
    z: f64,
    ux: f64,
    uz: f64,
    half_road: f64,
}

impl Front {
    fn at(self, u: f64, v: f64) -> [f64; 2] {
        [
            self.x + self.ux * u - self.uz * v,
            self.z + self.uz * u + self.ux * v,
        ]
    }

    fn envelope(self, half: f64, depth: f64) -> Poly {
        let [x, z] = self.at(-half, 0.);
        rect(x, z, self.ux, self.uz, -self.uz, self.ux, half * 2., depth)
    }

    fn house(self, plan: &mut TownPlan, site: &TownSite, plot: Lot) {
        let id = plan.buildings.len();
        let [x, z] = self.at(plot.u, plot.v);
        let (ux, uz) = if !plot.inward {
            (self.ux, self.uz)
        } else {
            let turn = -plot.u.signum();
            (-self.uz * turn, self.ux * turn)
        };
        // A separate seed range keeps these distinct from the original lots.
        let lot = 1_000_000 + id as i64;
        let mut b = make_building(
            id,
            BuildingKind::Cottage,
            x,
            z,
            ux,
            uz,
            -uz,
            ux,
            plot.width * 0.5,
            plot.depth * 0.5,
            false,
            false,
            false,
            lot,
            site,
            &mut Rng::new(plan.seed ^ lot as u32),
        );
        b.floors = plot.floors;
        b.household = b.household.min(2);
        b.style.no_jetty = true;
        b.style.street_life = site.culture.street_life;
        if site.culture.fortress {
            b.cover = RoofCover::Flat;
            b.pitch = 0.;
        }
        plan.buildings.push(b);
    }

    fn fixture(self, plan: &mut TownPlan, kind: FixtureKind, u: f64, v: f64, facing: f64) {
        let [x, z] = self.at(u, v);
        plan.fixtures.push(Fixture {
            id: plan.fixtures.len(),
            kind,
            x,
            z,
            yaw: self.uz.atan2(self.ux) + facing,
            building: None,
        });
    }

    fn court(
        self,
        plan: &mut TownPlan,
        style: StreetStyle,
        first: usize,
        layout: Layout,
    ) -> StreetSpan {
        use std::f64::consts::{FRAC_PI_2, PI};
        use FixtureKind::*;
        let start = self.at(0., -self.half_road);
        let end = self.at(0., if layout == Layout::Passage { 9. } else { 10. });
        plan.streets.push(TownStreet {
            kind: StreetKind::Lane,
            pts: vec![start[0], start[1], end[0], end[1]],
            width: COURT_WIDTH,
            closed: false,
        });
        // Keep the walk from the street to the rear door and the cross
        // passage between the two wings clear, including the users' stands.
        let [left, right, back] = match style {
            StreetStyle::Still => [Stall, Workbench, Barrel],
            StreetStyle::WarTent => [Trough, Chopblock, Woodpile],
            _ => [Garden, Offering, Garden],
        };
        // Set the benches forward at a rear passage so both doorways
        // open onto the same crosswalk. Keep the centre line free.
        let (near, far) = match layout {
            Layout::Passage => (2.1, 7.6),
            Layout::Hall => (2.6, 9.8),
            _ => (2.4, 9.1),
        };
        self.fixture(plan, left, -3., near, 0.);
        self.fixture(plan, right, 3., near, PI);
        self.fixture(plan, back, -3., far, FRAC_PI_2);
        self.fixture(plan, Bench, 3., far, -FRAC_PI_2);
        StreetSpan {
            first,
            style,
            into: [-self.uz, self.ux],
        }
    }
}

fn candidates(plan: &TownPlan) -> Vec<Front> {
    let mut ranked = Vec::new();
    for road in plan.streets.iter().filter(|s| {
        matches!(
            s.kind,
            StreetKind::Road | StreetKind::Lane | StreetKind::Track
        )
    }) {
        let mut line = road.pts.clone();
        if road.closed && line.len() >= 4 {
            line.extend_from_within(..2);
        }
        let pts = resample(&line, 2.4);
        for line in pts.windows(4).step_by(2) {
            let (dx, dz) = (line[2] - line[0], line[3] - line[1]);
            let len = dx.hypot(dz);
            if len < 0.01 {
                continue;
            }
            for sign in [-1., 1.] {
                let (ux, uz) = (sign * dx / len, sign * dz / len);
                let half_road = road.width * 0.5 + 1.35;
                let x = (line[0] + line[2]) * 0.5 - uz * half_road;
                let z = (line[1] + line[3]) * 0.5 + ux * half_road;
                let radius = flat::dist([x, z], plan.centre);
                if radius > plan.radius * 1.04 {
                    continue;
                }
                let near = plan
                    .buildings
                    .iter()
                    .map(|b| (x - b.cx).hypot(z - b.cz))
                    .fold(50., f64::min);
                ranked.push((
                    radius * 0.55 + near + if road.closed { 19. } else { 0. },
                    Front {
                        x,
                        z,
                        ux,
                        uz,
                        half_road,
                    },
                ));
            }
        }
    }
    ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
    ranked.into_iter().map(|(_, f)| f).collect()
}

pub(super) fn fill(
    plan: &mut TownPlan,
    site: &TownSite,
    style: StreetStyle,
    limit: u8,
    links: u8,
) -> Vec<StreetSpan> {
    if limit == 0 && links == 0 {
        return vec![];
    }
    let original_streets = plan.streets.len();
    let choices = if limit > 0 {
        candidates(plan)
    } else {
        Vec::new()
    };
    let mut space = clearance::Space::new(plan);
    let mut spans = Vec::new();
    let mut occupied = vec![];
    // Give complete commons first choice. A shallow frontage can still
    // support a pair of houses with a passage between them.
    for common in [true, false] {
        let mut built = 0;
        for &front in &choices {
            if built == limit {
                break;
            }
            let bounds = if common {
                front.envelope(12.6, 19.3)
            } else {
                front.envelope(9.6, 9.8)
            };
            if !space.fits(&bounds, site) {
                continue;
            }
            let first = plan.buildings.len();
            let layout = if common {
                Layout::choose(style, built as usize)
            } else {
                Layout::Row
            };
            for plot in layout.lots(built as usize, plan.seed) {
                front.house(plan, site, plot);
            }
            if !plan.buildings[first..]
                .iter()
                .all(|b| clearance::walkable(b, site))
            {
                plan.buildings.truncate(first);
                continue;
            }
            if common {
                spans.push(front.court(plan, style, first, layout));
            }
            space.reserve(bounds.clone());
            occupied.push(bounds);
            built += 1;
        }
    }
    if links > 0 {
        links::connect(
            plan,
            site,
            style,
            links,
            original_streets,
            &mut space,
            &mut occupied,
            &mut spans,
        );
    }
    clearance::trim_yards(plan, &occupied);
    spans
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::settlement::{
        geom2::point_in_poly,
        town::{dist_to_line, plan_town},
    };

    #[test]
    fn short_row_cannot_reclaim_a_court_on_the_same_kerb() {
        let site = TownSite::new(1, 0., 0., 2., &|_, _| 0.);
        for angle in [0_f64, 0.443, 1.882, std::f64::consts::PI] {
            let front = Front {
                x: 4190.,
                z: -2670.,
                ux: angle.cos(),
                uz: angle.sin(),
                half_road: 4.,
            };
            let mut space =
                clearance::Space::empty(rect(4100., -2780., 1., 0., 0., 1., 200., 200.));
            let small = front.envelope(9.6, 9.8);
            assert!(space.fits(&small, &site));
            space.reserve(front.envelope(12.6, 19.3));
            assert!(!space.fits(&small, &site));
        }
    }

    #[test]
    fn court_must_fit_the_whole_dry_strip() {
        let front = Front {
            x: 0.,
            z: 0.,
            ux: 1.,
            uz: 0.,
            half_road: 4.,
        };
        let shape = front.envelope(12.6, 19.3);
        let mut space = clearance::Space::empty(rect(-40., -40., 1., 0., 0., 1., 80., 80.));
        let mut site = TownSite::new(1, 0., 0., 2., &|_, _| 0.);
        assert!(space.fits(&shape, &site));
        site.water = Some(&|x, z| if x.abs() < 1. && z > 7. { 1. } else { -1. });
        assert!(!space.fits(&shape, &site));
        site.water = None;
        space.reserve(rect(-22., 9., 1., 0., 0., 1., 44., 1.));
        assert!(!space.fits(&shape, &site));
    }

    #[test]
    fn mirrored_groups_fit_the_reserved_ground_and_keep_the_lane_open() {
        for style in [
            StreetStyle::WarTent,
            StreetStyle::Terrace,
            StreetStyle::Still,
        ] {
            for i in 0..6 {
                let layout = Layout::choose(style, i);
                assert_ne!(layout, Layout::choose(style, i + 1));
                for seed in [0, 1, u32::MAX - 1, u32::MAX] {
                    for form in [layout, Layout::Row] {
                        let lots: Vec<_> = form.lots(i, seed).collect();
                        assert!(lots[0].u < lots[1].u);
                        let (half, depth) = if form == Layout::Row {
                            (9.6, 9.8)
                        } else {
                            (12.6, 19.3)
                        };
                        let bounds = |b: &Lot| {
                            let (w, d) = if b.inward {
                                (b.depth, b.width)
                            } else {
                                (b.width, b.depth)
                            };
                            (b.u - w / 2., b.u + w / 2., b.v - d / 2., b.v + d / 2.)
                        };
                        for (k, lot) in lots.iter().enumerate() {
                            let (l, r, start, end) = bounds(lot);
                            assert!(
                                l >= -half + 1.
                                    && r <= half - 1.
                                    && start >= 1.
                                    && end <= depth - 1.
                            );
                            if form != Layout::Row {
                                assert!(start >= 10. || l >= 4.8 || r <= -4.8);
                            }
                            for other in &lots[..k] {
                                let (a, b, c, d) = bounds(other);
                                assert!((l - b).max(a - r).max(start - d).max(c - end) >= 2.);
                            }
                        }
                    }
                }
            }
        }
    }

    // Follow the centre line from the street, then turn to each door.
    // Include a walker's radius beside furniture and the other buildings.
    fn check_approaches(town: &TownPlan, court: &StreetSpan, lane: &TownStreet) {
        use engine::settlement::{fixtures::fixture_blocks, town::dist_to_poly};
        let [dx, dz] = court.into;
        let (x, z) = (lane.pts[0], lane.pts[1]);
        for b in &town.buildings[court.first..court.first + 3] {
            let v = dx * (b.door[0] - x) + dz * (b.door[1] - z);
            let bend = [x + v * dx, z + v * dz];
            for (p, q) in [([x, z], bend), (bend, [b.door[0], b.door[1]])] {
                for step in 0..=50 {
                    let t = step as f64 / 50.;
                    let x = p[0] + t * (q[0] - p[0]);
                    let z = p[1] + t * (q[1] - p[1]);
                    assert!(
                        town.fixtures.iter().all(|f| !fixture_blocks(f, x, z, 0.45)),
                        "fixture near door {}",
                        b.id
                    );
                    for other in &town.buildings[court.first..court.first + 3] {
                        assert!(
                            !point_in_poly(&other.poly, x, z)
                                && dist_to_poly(&other.poly, x, z) > 0.45,
                            "wall near door {}",
                            b.id
                        );
                    }
                }
            }
        }
    }

    fn check_link(town: &TownPlan, old: &TownPlan, lane: &TownStreet) {
        use engine::settlement::{
            dress::yard_fence_spans, fixtures::fixture_blocks, geom2::dist_sq_point_seg,
            town::dist_to_poly,
        };
        let p = &lane.pts;
        for q in p.chunks_exact(2) {
            assert!(
                old.streets.iter().any(|r| {
                    dist_to_line(&r.pts, q[0], q[1]) < 0.01
                        || (r.closed && dist_to_poly(&r.pts, q[0], q[1]) < 0.01)
                }),
                "lane ends away from a street at {q:?}"
            );
        }
        let fences = yard_fence_spans(town, &|_, _| true);
        let len = flat::dist([p[2], p[3]], [p[0], p[1]]);
        let (dx, dz) = ((p[2] - p[0]) / len, (p[3] - p[1]) / len);
        for i in 0..=200 {
            let d = len * (i as f64 / 200.);
            for u in [-1., 0., 1.] {
                let x = p[0] + d * dx + u * dz;
                let z = p[1] + d * dz - u * dx;
                assert!(town.fixtures.iter().all(|f| !fixture_blocks(f, x, z, 0.5)));
                assert!(town
                    .buildings
                    .iter()
                    .all(|b| !point_in_poly(&b.poly, x, z) && dist_to_poly(&b.poly, x, z) > 0.5));
                assert!(
                    fences
                        .iter()
                        .all(|f| dist_sq_point_seg(x, z, f[0], f[1], f[2], f[3]) > 0.36),
                    "fence in crossing at {x},{z}"
                );
            }
        }
    }

    #[test]
    #[ignore = "slow: build each courtyard town on its actual terrain"]
    fn courts_preserve_streets_and_open_doors() {
        use crate::towns::{town_site, MapTowns};
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let land = std::sync::Arc::new(
            crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap(),
        );
        let towns = MapTowns::new(land.clone());
        let height = |x: f64, z: f64| land.height(x as f32, z as f32) as f64;
        let water = |x: f64, z: f64| {
            land.water_level(x as f32, z as f32)
                .map_or(-1., |w| w as f64 - height(x, z))
        };
        for place in land
            .map
            .places
            .iter()
            .filter(|p| p.street_courts > 0 || p.cross_lanes > 0)
        {
            let mut site = town_site(&land.map, place, &height).unwrap();
            site.water = Some(&water);
            let old = plan_town(&site);
            let drawn = towns.plan_of(&place.id).unwrap();
            let town = &drawn.plan;
            if place.street_courts > 0 {
                assert!(!drawn.spans.is_empty(), "{}", place.id);
            }
            assert!(town.streets.starts_with(&old.streets));
            assert!(town.fixtures.starts_with(&old.fixtures));
            let lanes = &town.streets[old.streets.len()..];
            let (courts, through) =
                lanes.split_at(lanes.iter().take_while(|r| r.width == COURT_WIDTH).count());
            assert!(through.len() <= place.cross_lanes as usize);
            if place.cross_lanes > 0 {
                assert!(!through.is_empty(), "{}", place.id);
            }
            for lane in through {
                check_link(town, &old, lane);
            }
            if !through.is_empty() {
                let mut before = old.clone();
                let style = land.map.town_recipe(place).unwrap().unwrap().style.street();
                fill(&mut before, &site, style, place.street_courts, 0);
                assert!(town.streets.starts_with(&before.streets));
                assert!(town.fixtures.starts_with(&before.fixtures));
                for b in &before.buildings {
                    assert_eq!(town.buildings[b.id].door, b.door);
                }
                let additions = &town.buildings[before.buildings.len()..];
                assert!(additions.len() >= 2 * through.len());
                for b in additions {
                    for i in 0..=10 {
                        let reach = i as f64 * 0.5;
                        let (x, z) = (b.door[0] - b.vx * reach, b.door[1] - b.vz * reach);
                        assert!(town
                            .fixtures
                            .iter()
                            .all(|f| !engine::settlement::fixtures::fixture_blocks(f, x, z, 0.45)));
                        if i == 10 {
                            assert!(through
                                .iter()
                                .any(|r| dist_to_line(&r.pts, x, z) < r.width / 2.));
                        }
                    }
                }
            }
            assert!(courts.len() <= drawn.spans.len());
            for (court, lane) in drawn.spans.iter().zip(courts) {
                check_approaches(town, court, lane);
            }
            assert_eq!(town.harbour_way(), old.harbour_way());
            for b in &old.buildings {
                let after = &town.buildings[b.id];
                assert_eq!(b.door, after.door);
                assert_eq!(b.trade, after.trade);
            }
            for b in &town.buildings[old.buildings.len()..] {
                assert!(clearance::walkable(b, &site));
                assert!(town
                    .buildings
                    .iter()
                    .filter(|p| p.id != b.id)
                    .all(|p| !polys_meet(&b.poly, &p.poly)
                        && !point_in_poly(&b.poly, p.door[0], p.door[1])));
                for p in b.poly.chunks_exact(2) {
                    assert!(old
                        .streets
                        .iter()
                        .all(|s| dist_to_line(&s.pts, p[0], p[1]) >= s.width * 0.5));
                }
            }
            for f in &town.fixtures[old.fixtures.len()..] {
                let polys = town.buildings.iter().map(|b| &b.poly).collect::<Vec<_>>();
                assert!(
                    engine::settlement::fixtures::fixture_clear(
                        f,
                        &polys,
                        point_in_poly,
                        engine::settlement::town::dist_to_poly
                    ),
                    "{f:?}"
                );
            }
        }
    }
}
