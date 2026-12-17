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
mod clearance;

#[derive(Clone, Copy, Debug)]
pub(super) struct Court {
    pub first: usize,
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

    fn house(self, plan: &mut TownPlan, site: &TownSite, u: f64, v: f64, turn: f64, width: f64) {
        let id = plan.buildings.len();
        let [x, z] = self.at(u, v);
        let (ux, uz) = if turn == 0. {
            (self.ux, self.uz)
        } else {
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
            width * 0.5,
            2.8,
            false,
            false,
            false,
            lot,
            site,
            &mut Rng::new(plan.seed ^ lot as u32),
        );
        b.floors = if turn == 0. || b.seed % 3 != 0 { 2 } else { 1 };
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

    fn court(self, plan: &mut TownPlan, style: StreetStyle, first: usize) -> Court {
        use std::f64::consts::{FRAC_PI_2, PI};
        use FixtureKind::*;
        let start = self.at(0., -self.half_road);
        let end = self.at(0., 10.);
        plan.streets.push(TownStreet {
            kind: StreetKind::Lane,
            pts: vec![start[0], start[1], end[0], end[1]],
            width: 9.6,
            closed: false,
        });
        // Keep the walk from the street to the rear door and the cross
        // passage between the two wings clear, including the users' stands.
        let [left, right, back] = match style {
            StreetStyle::Still => [Stall, Workbench, Barrel],
            StreetStyle::WarTent => [Trough, Chopblock, Woodpile],
            _ => [Garden, Offering, Garden],
        };
        self.fixture(plan, left, -3., 2.4, 0.);
        self.fixture(plan, right, 3., 2.4, PI);
        self.fixture(plan, back, -3., 9.1, FRAC_PI_2);
        self.fixture(plan, Bench, 3., 9.1, -FRAC_PI_2);
        Court { first, style }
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
                let radius = (x - plan.centre[0]).hypot(z - plan.centre[1]);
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
) -> Vec<Court> {
    if limit == 0 {
        return vec![];
    }
    let choices = candidates(plan);
    let mut space = clearance::Space::new(plan);
    let mut courts = Vec::new();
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
            // The wings face each other, with two open passages at
            // the back. Both members of a shallow pair face the street.
            for hand in [-1., 1.] {
                if common {
                    front.house(plan, site, hand * 8.3, 6., -hand, 8.6);
                } else {
                    front.house(plan, site, 4.6 * hand, 5.6, 0., 7.1);
                }
            }
            if common {
                front.house(plan, site, 0., 15., 0., 9.);
            }
            if !plan.buildings[first..]
                .iter()
                .all(|b| clearance::walkable(b, site))
            {
                plan.buildings.truncate(first);
                continue;
            }
            if common {
                courts.push(front.court(plan, style, first));
            }
            space.reserve(bounds.clone());
            occupied.push(bounds);
            built += 1;
        }
    }
    clearance::trim_yards(plan, &occupied);
    courts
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
        for place in land.map.places.iter().filter(|p| p.street_courts > 0) {
            let mut site = town_site(&land.map, place, &height).unwrap();
            site.water = Some(&water);
            let old = plan_town(&site);
            let drawn = towns.plan_of(&place.id).unwrap();
            let town = &drawn.plan;
            assert!(!drawn.courts.is_empty(), "{}", place.id);
            assert!(town.streets.starts_with(&old.streets));
            assert!(town.fixtures.starts_with(&old.fixtures));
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
