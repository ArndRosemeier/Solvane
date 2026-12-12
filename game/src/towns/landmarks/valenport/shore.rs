//! Broken limestone and salt scrub, looking back from Sapphire Bay.
//! The low shelves follow the cut of the quay. The dark trees stand farther
//! inland, either side of the sightline between the gate and the ships.

use super::{Art, Continent, TownPlan};
use crate::{
    land::{quad, sprig_kind, PEBBLE, PEBBLE_SCALE},
    towns::MapTowns,
};
use engine::glam::Vec2;
use engine::prelude::*;
use engine::settlement::{
    geom2::dist_point_poly_edge,
    town::dist_to_line,
    town_wall::{inside_wall, wall_blocks},
};
use solvane_areas::noise::{hash3, Rng};

#[derive(Clone, Copy)]
enum Crown {
    Shelf,
    Pine,
    Cypress,
    Olive,
}

// Composition anchors, like Millbank's willows. The flags and gate may
// move with a new plan: admit a whole bed or none of it via beds().
const BEDS: &[(f32, f32, f32, Crown)] = {
    use Crown::*;
    &[
        // Western point and the bank behind the long curve.
        (-2718., -579., 14., Shelf),
        (-2709., -566., 9., Pine),
        (-2692., -572., 3., Olive),
        (-2673., -575., -12., Shelf),
        (-2665., -568., -23., Pine),
        (-2653., -587., -41., Shelf),
        (-2645., -590., -35., Olive),
        (-2640., -599., -38., Shelf),
        (-2634., -603., -43., Shelf),
        // Sightline through the arch. The cypresses bracket it in pairs.
        (-2630., -594., 24., Olive),
        (-2622., -595., 31., Shelf),
        (-2613., -589., 34., Cypress),
        (-2616., -585., 29., Cypress),
        (-2622., -614., -39., Shelf),
        (-2616., -617., -28., Shelf),
        (-2612., -607., -147., Shelf),
        (-2603., -601., -151., Cypress),
        (-2597., -599., -148., Cypress),
        // Eastern bend, leaving the lighthouse in the open.
        (-2592., -611., 18., Shelf),
        (-2580., -605., 23., Shelf),
        (-2571., -597., 24., Pine),
        (-2559., -594., 28., Shelf),
        (-2550., -589., 19., Olive),
    ]
};

struct Bed {
    at: Vec2,
    along: Vec2,
    crown: Crown,
    key: u64,
}

const REACH: f32 = 3.4;
const MIN: Vec2 = Vec2::new(-2730., -630.);
const MAX: Vec2 = Vec2::new(-2540., -555.);

fn beds<'a>(
    plan: &'a TownPlan,
    land: &'a Continent,
    min: Vec2,
    max: Vec2,
) -> impl Iterator<Item = Bed> + 'a {
    BEDS.iter().filter_map(move |&(x, z, angle, crown)| {
        let at = Vec2::new(x, z);
        if at.distance_squared(at.clamp(min, max)) > REACH * REACH {
            return None;
        }
        let h = plan.harbour.as_ref()?;
        let w = plan.wall.as_ref()?;
        let r = f64::from(REACH);
        let (a, b) = (f64::from(x), f64::from(z));
        if h.floor(a, b).is_some()
            || dist_point_poly_edge(&h.quay, a, b) <= r
            || inside_wall(w, a, b)
            || wall_blocks(w, a, b, r + 0.8)
            || w.gates
                .iter()
                .any(|g| (g.x - a).hypot(g.z - b) <= g.half + r)
            || plan.streets.iter().any(|s| {
                let d = if s.closed {
                    dist_point_poly_edge(&s.pts, a, b)
                } else {
                    dist_to_line(&s.pts, a, b)
                };
                d <= s.width * 0.5 + r + 0.45
            })
            || plan.buildings.iter().any(|house| {
                (house.cx - a).hypot(house.cz - b) <= house.hu.hypot(house.hv) + r + 1.5
            })
            || land
                .road_at(x, z)
                .is_some_and(|road| road.distance <= road.width_m * 0.5 + REACH)
        {
            return None;
        }
        let along = Vec2::from_angle(angle.to_radians());
        if [Vec2::ZERO, along, -along, along.perp(), -along.perp()]
            .into_iter()
            .any(|v| {
                let p = at + v * REACH;
                land.height(p.x, p.y) < land.water_level(p.x, p.y).unwrap_or(0.) + 0.12
            })
        {
            return None;
        }
        Some(Bed {
            at,
            along,
            crown,
            key: hash3(0x331, x as i64, z as i64),
        })
    })
}

impl Bed {
    fn scatter(&self, emit: &mut impl FnMut(&'static str, u64, Place)) {
        let mut rng = Rng::new(self.key);
        let mut put = |kind: &'static str, p: Vec2, size: Vec3, degrees: f32, tint| {
            let place = Place::new(p.x, 0., p.y)
                .with_yaw_deg(degrees)
                .with_stretch(size)
                .with_tint(tint);
            emit(
                kind,
                hash3(self.key, (p.x * 100.) as i64, (p.y * 100.) as i64),
                place,
            );
        };
        let yaw = -self.along.y.atan2(self.along.x).to_degrees();
        let limestone = Color {
            r: 1.55,
            g: 1.44,
            b: 1.25,
            a: 1.,
        };
        let front = -self.along.perp();
        match self.crown {
            Crown::Shelf => {
                // A joint along the bedding plane, a lower lip, then scree.
                put(
                    "slab",
                    self.at,
                    Vec3::new(rng.range([1.25, 1.8]), rng.range([1.1, 1.85]), 1.),
                    yaw,
                    limestone,
                );
                put(
                    "block",
                    self.at + front * 0.84 + self.along * rng.range([-1., 1.]),
                    Vec3::new(1.05, 0.44, 0.57),
                    yaw + rng.range([-13., 13.]),
                    limestone,
                );
            }
            crown => {
                let (kind, scale) = match crown {
                    Crown::Pine => ("stone_pine", rng.range([0.82, 1.12])),
                    Crown::Cypress => ("cypress", rng.range([0.95, 1.45])),
                    _ => ("olive", rng.range([0.8, 1.14])),
                };
                put(
                    kind,
                    self.at,
                    Vec3::splat(scale),
                    rng.f32() * 360.,
                    Color::WHITE,
                );
            }
        }
        for i in 0..rng.count([4, 7]) {
            let direction = Vec2::from_angle(i as f32 * 2.4 + rng.range([-0.25, 0.25]));
            let p = self.at + direction * rng.range([1.55, 2.52]);
            let size = rng.range([0.28, 0.75]);
            put(
                sprig_kind("dry_shrub"),
                p,
                Vec3::splat(size),
                rng.f32() * 360.,
                Color::WHITE,
            );
        }
        for _ in 0..rng.count([2, 4]) {
            let p =
                self.at + front * rng.range([1.65, 2.46]) + self.along * rng.range([-1.65, 1.65]);
            let size = rng.range([0.15, PEBBLE_SCALE]);
            put(
                PEBBLE,
                p,
                Vec3::new(size, size * 0.68, size),
                rng.f32() * 360.,
                limestone,
            );
        }
    }
}

/// The normal streamed models bring their own LODs, wind and scaled
/// footings. Ground paint already requested the port plan on this tile.
pub(crate) fn plant(
    towns: &MapTowns,
    land: &Continent,
    min: Vec2,
    max: Vec2,
    mut emit: impl FnMut(&'static str, u64, Place),
) {
    if max.cmplt(MIN).any() || min.cmpgt(MAX).any() {
        return;
    }
    for &k in &towns.ports {
        let t = &towns.towns[k];
        if land.map.places[t.place].id == "valenport" {
            if let Some(Some(town)) = t.planned.get() {
                for bed in beds(&town.plan, land, min, max) {
                    bed.scatter(&mut emit);
                }
            }
            break;
        }
    }
}

// A single prepared mesh of low flowers among the sage. Each tuft is a
// spray of tapered leaves carrying a few bells, taller for sea lavender.
pub(super) fn build(plan: &TownPlan, land: &Continent, art: &mut Art) -> EngineResult<()> {
    let Some(h) = &plan.harbour else {
        return Ok(());
    };
    let [x, z] = h.landing();
    let origin = Vec3::new(x as f32, 0., z as f32);
    let mut flowers = Mesh::new();
    for bed in beds(plan, land, MIN, MAX) {
        let mut rng = Rng::new(bed.key ^ 0x551);
        for i in 0..5 {
            let d =
                bed.along * rng.range([-1.85, 1.85]) - bed.along.perp() * rng.range([1.62, 2.38]);
            let p = bed.at + d;
            let root = Vec3::new(p.x, land.height(p.x, p.y) - 0.055, p.y) - origin;
            let petal = match i {
                0 => rgb(188, 135, 237),
                1 => rgb(255, 244, 215),
                2 if rng.chance(0.5) => rgb(237, 68, 43),
                _ => rgb(255, 199, 31),
            };
            for _ in 0..rng.count([7, 12]) {
                let v = Vec2::from_angle(rng.f32() * std::f32::consts::TAU);
                let out = Vec3::new(v.x, 0., v.y);
                let side = Vec3::Y.cross(out);
                let base = root + out * rng.range([0., 0.19]);
                let tip = base
                    + out * rng.range([0.06, 0.27])
                    + Vec3::Y * (rng.range([0.24, 0.47]) + if i == 0 { 0.17 } else { 0. });
                let leaf = rgb(92, 112, 62).lerp(rgb(161, 170, 101), rng.f32());
                quad(
                    &mut flowers,
                    &Mat4::IDENTITY,
                    [
                        base - side * 0.026,
                        base + side * 0.026,
                        tip + side * 0.005,
                        tip - side * 0.005,
                    ],
                    Vec3::Y - out,
                    leaf,
                )?;
                // A flared cap turned toward the sun. Lavender has a long spike.
                let cap = tip + Vec3::Y * if i == 0 { 0.11 } else { 0.032 };
                let radius = if i == 0 { 0.022 } else { 0.037 };
                let color = petal.lerp(Color::WHITE, rng.range([0., 0.19]));
                for dir in [side, out] {
                    let width = dir * radius;
                    quad(
                        &mut flowers,
                        &Mat4::IDENTITY,
                        [
                            tip - width * 0.35,
                            tip + width * 0.35,
                            cap + width,
                            cap - width,
                        ],
                        Vec3::Y + dir.cross(Vec3::Y),
                        color,
                    )?;
                }
                quad(
                    &mut flowers,
                    &Mat4::IDENTITY,
                    [
                        cap - side * radius,
                        cap + out * radius,
                        cap + side * radius,
                        cap - out * radius,
                    ],
                    Vec3::Y,
                    color,
                )?;
            }
        }
    }
    if flowers.point_count() > 0 {
        art.add(flowers, Place::new(origin.x, 0., origin.z));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shore_scatter_stays_inside_the_reserved_beds() {
        for &(x, z, angle, crown) in BEDS {
            let at = Vec2::new(x, z);
            let bed = Bed {
                at,
                along: Vec2::from_angle(angle.to_radians()),
                crown,
                key: hash3(0x331, x as i64, z as i64),
            };
            assert!((at - Vec2::splat(REACH)).cmpge(MIN).all());
            assert!((at + Vec2::splat(REACH)).cmple(MAX).all());
            let mut count = 0;
            let mut pebbles = 0;
            let mut sprigs = 0;
            bed.scatter(&mut |kind, _, p| {
                if kind == sprig_kind("dry_shrub") {
                    sprigs += 1;
                }
                let r = match kind {
                    "slab" => 1.4 * p.stretch.x,
                    "block" => 1.3 * p.stretch.x,
                    PEBBLE => {
                        pebbles += 1;
                        assert!(p.stretch.max_element() <= PEBBLE_SCALE);
                        1.3 * p.stretch.x
                    }
                    "boulder" | "dry_shrub" => panic!("small shore detail drew a full-size batch"),
                    _ => 0.8,
                };
                assert!(
                    at.distance(Vec2::new(p.position.x, p.position.z)) + r <= REACH,
                    "{kind} escaped at {at:?}"
                );
                count += 1;
            });
            assert!((7..=13).contains(&count));
            assert!((2..=4).contains(&pebbles));
            assert!((4..=7).contains(&sprigs));
        }
        let land = include_str!("../../../land.rs");
        let body = land
            .split("shore::plant(")
            .nth(1)
            .unwrap()
            .split("});")
            .next()
            .unwrap();
        assert!(body.contains("tile.contains(") && body.contains("self.stand("));
    }
}
