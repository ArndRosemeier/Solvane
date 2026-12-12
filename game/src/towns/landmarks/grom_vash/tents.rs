//! Visiting clans on the sides and behind the high hall, inside its
//! reserved grounds. Only the tents of an Engine camp, no palisade, fires,
//! population, or gameplay camp in the town.
use super::Art;
use crate::towns::in_building;
use engine::prelude::*;
use engine::settlement::{
    building::BuildingMat,
    camp::{camp_mesh, CampPlan, CampTent, TentKind},
    clip::Shape,
    draw::{engine_mesh, split_by_mat, TownLook},
    geom2::point_in_poly,
    town::{dist_to_line, dist_to_poly, TownBuilding, TownPlan},
};
use solvane_areas::continent::Continent;
use std::f64::consts::{PI, TAU};

/// Enclose the corner poles, a dome's square collider, and the pegs
/// 1.6 m beyond either end of a ridge tent (Engine's detailed mesh).
fn reach(t: &CampTent) -> f64 {
    match t.kind {
        TentKind::Ridge => (t.half_l + 1.7).max((t.half_w + 0.25).hypot(t.half_l + 0.35)),
        TentKind::Dome => t.half_w * std::f64::consts::SQRT_2,
        TentKind::LeanTo => (t.half_w + 0.5).hypot(t.half_l + 0.5),
    }
}

fn inside(yard: &Shape, x: f64, z: f64, r: f64) -> bool {
    point_in_poly(&yard.outer, x, z)
        && dist_to_poly(&yard.outer, x, z) >= r
        && yard
            .holes
            .iter()
            .all(|h| !point_in_poly(h, x, z) && dist_to_poly(h, x, z) >= r)
}

/// Reserve walking room outside the furthest peg. Named posts and their
/// visitors gather at doors and fixtures, the watch in the market and gates.
fn clear(plan: &TownPlan, t: &CampTent, placed: &[CampTent]) -> bool {
    let (x, z, r) = (t.x, t.z, reach(t) + 1.25);
    let distance = |a: f64, b: f64| (a - x).hypot(b - z);
    plan.seat_grounds
        .as_ref()
        .is_some_and(|yard| inside(yard, x, z, r))
        && placed.iter().all(|p| distance(p.x, p.z) >= r + reach(p))
        && !point_in_poly(&plan.market, x, z)
        && dist_to_poly(&plan.market, x, z) >= r + 2.
        && plan
            .streets
            .iter()
            .all(|s| dist_to_line(&s.pts, x, z) >= r + s.width * 0.5)
        && plan.buildings.iter().all(|b| {
            distance(b.door[0], b.door[1]) >= r + 6.
                && !point_in_poly(&b.poly, x, z)
                && dist_to_poly(&b.poly, x, z) >= r
        })
        && plan.fixtures.iter().all(|f| distance(f.x, f.z) >= r + 4.)
        && plan.fortress.as_ref().is_none_or(|f| {
            f.pieces.iter().all(|p| distance(p.x, p.z) >= r + 1.)
                && f.arena
                    .as_ref()
                    .is_none_or(|a| distance(a.x, a.z) >= r + a.outer() + 2.)
        })
}

/// Sample along both axes and out to the corners. The hem sits just
/// below the lowest sample so the hides meet the earth on a slight slope.
fn fit(t: &mut CampTent, height: &impl Fn(f64, f64) -> f64) -> bool {
    let mut lo = height(t.x, t.z);
    let mut hi = lo;
    for k in 0..8 {
        let (s, c) = (t.yaw + TAU * k as f64 / 8.).sin_cos();
        let r = if t.kind == TentKind::Dome {
            t.half_w
        } else {
            reach(t)
        };
        let y = height(t.x + r * s, t.z + r * c);
        lo = lo.min(y);
        hi = hi.max(y);
    }
    t.y = lo + 0.02;
    hi - lo <= 0.48
}

pub(super) fn build(
    plan: &TownPlan,
    b: &TownBuilding,
    land: &Continent,
    art: &mut Art,
    hall: &mut super::Hall,
    anchor: Place,
) -> EngineResult<()> {
    let height = |x: f64, z: f64| land.height(x as f32, z as f32) as f64;
    let mut camp = CampPlan {
        seed: b.seed,
        centre: [b.cx, b.cz],
        radius: 0.,
        ring: vec![],
        gates: vec![],
        tents: vec![],
        pieces: vec![],
        spots: vec![],
        trodden: vec![],
    };
    // Two staggered family groups. The larger ridge tents face the square,
    // a low open shelter and sleeping tents turn into the space between.
    // Try nearby positions within each slot if the plot has a clipped edge.
    for (clan, side) in [-1., 1.].into_iter().enumerate() {
        let flank = b.hu + 7.;
        for (kind, across, into, yaw, w, l, h) in [
            (
                TentKind::Ridge,
                flank,
                -b.hv + side * 0.7,
                PI + side * 0.32,
                2.45,
                2.65,
                3.75,
            ),
            (
                TentKind::LeanTo,
                flank + 1.2,
                0.4,
                -side * 1.36,
                2.15,
                1.65,
                3.,
            ),
            (
                TentKind::Dome,
                flank,
                b.hv - side,
                -side * 0.3,
                2.4,
                2.4,
                3.1,
            ),
            (
                TentKind::Ridge,
                b.hu - 4.2,
                b.hv + 6.,
                side * 0.65,
                2.1,
                2.2,
                3.35,
            ),
        ] {
            for (du, dv) in [(0., 0.), (-1., 1.7), (2., -2.), (0., 3.5)] {
                let p = in_building(b, side * (across + du), 0., into + dv);
                let mut t = CampTent {
                    x: p.x.into(),
                    z: p.z.into(),
                    y: 0.,
                    yaw: yaw + b.vx.atan2(b.vz),
                    kind,
                    half_w: w,
                    half_l: l,
                    height: h,
                    clan,
                };
                if clear(plan, &t, &camp.tents) && fit(&mut t, &height) {
                    camp.tents.push(t);
                    break;
                }
            }
        }
    }
    #[cfg(test)]
    println!("grom_vash: {} clan tents", camp.tents.len());
    if camp.tents.is_empty() {
        return Ok(());
    }

    // Dress only the accepted tents. Carry the same footprint and heading
    // into the hall's existing material batches.
    let local = anchor.to_matrix().inverse();
    for t in &camp.tents {
        if matches!(t.kind, TentKind::Ridge) {
            let frame = local
                * Mat4::from_translation(Vec3::new(t.x as f32, t.y as f32, t.z as f32))
                * Mat4::from_rotation_y(t.yaw as f32)
                * Mat4::from_translation(Vec3::Z * t.half_l as f32);
            super::crown::tent(hall, frame, t.half_w as f32, t.height as f32, t.clan)?;
        }
    }

    // Batch both clans together. The Engine recipes share two surfaces,
    // oak and hide. Its camp solids also leave the lean-to fronts open.
    let origin = [b.cx, b.floor_y, b.cz];
    let place = Place::new(b.cx as f32, b.floor_y as f32, b.cz as f32);
    let meshes = split_by_mat(&camp_mesh(&camp, &height, origin, true));
    for (mesh, mat) in meshes.iter().zip(BuildingMat::ALL) {
        if !mesh.index.is_empty() {
            art.add(engine_mesh(mesh, mat, TownLook::default().age)?, place);
        }
    }
    for s in camp.solids() {
        let [x, y, z] = s.foot.map(|v| v as f32);
        let half = s.height as f32 * 0.5;
        let r = s.radius as f32;
        art.solid(Place::new(x, y + half, z), Vec3::new(r, half, r));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tent_pegs_stay_in_the_yard_and_out_of_holes() {
        let yard = Shape {
            outer: vec![0., 0., 40., 0., 40., 40., 0., 40.],
            holes: vec![vec![16., 16., 16., 24., 24., 24., 24., 16.]],
        };
        let mut t = CampTent {
            x: 8.,
            y: 0.,
            z: 20.,
            yaw: 0.,
            kind: TentKind::Ridge,
            half_w: 2.,
            half_l: 2.5,
            height: 3.,
            clan: 0,
        };
        assert!(inside(&yard, t.x, t.z, reach(&t)));
        for x in [-8., 4., 12., 20.] {
            assert!(!inside(&yard, x, t.z, reach(&t)));
        }
        assert!(fit(&mut t, &|_, _| 10.));
        assert!(!fit(&mut t, &|_, z| z * 0.1));
    }
}
