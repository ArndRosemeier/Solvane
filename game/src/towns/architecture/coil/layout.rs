//! Pack the actual households along an Archimedean spiral. Rotate each
//! entire plot, including its working yard, so the floor plan stays usable.
use engine::settlement::{
    fixtures::{fixture_clear, fixture_solid},
    geom2::point_in_poly,
    town::{
        dist_to_line, dist_to_poly, ground_under, BuildingKind, Fixture, StreetKind, TownBuilding,
        TownPlan, TownSite, TownStreet,
    },
};
use solvane_base::flat;
use std::f64::consts::TAU;

const FRONT: f64 = 26.;
const PITCH: f64 = 31.;
const APRON: f64 = 6.7;
const START: f64 = 1.21;

fn radius(t: f64) -> f64 {
    FRONT + t * PITCH / TAU
}

pub(in super::super) fn plan(plan: &mut TownPlan, site: &TownSite) {
    // Keep the market, including the player start, and all approach roads.
    // The old subdivision and its fences no longer describe these plots.
    plan.streets.retain(|s| s.kind == StreetKind::Road);
    plan.blocks.clear();
    plan.lots.clear();
    plan.yards.clear();
    plan.quarters.clear();
    plan.temple_grounds = None;
    let [x, z] = plan.centre;
    let mut order: Vec<_> = plan.buildings.iter_mut().collect();
    order.sort_by_key(|b| {
        (
            b.kind != BuildingKind::Temple,
            b.trade.is_empty(),
            -b.floors,
            b.kind == BuildingKind::Cottage,
        )
    });
    let mut cursor = 0.;
    for b in order {
        // Reserve a wedge at the narrowest (street) end, including a gap
        // for the two projecting eaves. Skip wedges cut by a spoke.
        let sweep = (0.63 * b.hu).min(0.73 * b.hv).min(4.2);
        let front = 0.57 * sweep;
        loop {
            let half = (b.hu + 1.6).atan2(radius(cursor) - front);
            let t = cursor + half;
            let (s, c) = (START + t).sin_cos();
            let d = radius(t) + b.hv;
            let (cx, cz) = (x + c * d, z + s * d);
            let blocked = plan.streets.iter().any(|road| {
                let margin = road.width * 0.5 + 2.;
                road.pts.chunks_exact(2).any(|p| {
                    let (dx, dz) = (p[0] - cx, p[1] - cz);
                    (dx * s - dz * c).abs() < b.hu + margin
                        && (dx * c + dz * s + front * 0.5).abs() < b.hv + margin + front * 0.5
                })
            });
            if !blocked {
                move_plot(b, &mut plan.fixtures, site, [cx, cz], START + t, sweep);
                super::shape(b);
                cursor = t + half;
                break;
            }
            cursor += 0.017;
        }
    }

    let mut pts = vec![x, z];
    let mut t = 0.;
    while t <= cursor + 0.045 {
        let (s, c) = (START + t).sin_cos();
        let r = radius(t) - APRON;
        pts.extend([x + c * r, z + s * r]);
        t += 0.04;
    }
    plan.streets.push(TownStreet {
        kind: StreetKind::Lane,
        pts,
        width: 5.,
        closed: false,
    });
    clear_way(plan);
}

fn move_plot(
    b: &mut TownBuilding,
    fixtures: &mut [Fixture],
    site: &TownSite,
    [cx, cz]: [f64; 2],
    heading: f64,
    sweep: f64,
) {
    let turn = heading - b.vz.atan2(b.vx);
    let (s, c) = turn.sin_cos();
    let (x, z) = (b.cx, b.cz);
    let rotate = |u: f64, v: f64| {
        (
            cx + c * (u - x) - s * (v - z),
            cz + s * (u - x) + c * (v - z),
        )
    };
    b.cx = cx;
    b.cz = cz;
    (b.vz, b.vx) = heading.sin_cos();
    b.angle += turn;
    b.bend(sweep);
    let curve = b.crescent();
    (b.door[0], b.door[1]) = rotate(b.door[0], b.door[1]);
    b.door[2] += turn;
    if let Some(sa) = &mut b.sanctuary {
        (sa.cx, sa.cz) = rotate(sa.cx, sa.cz);
    }
    for f in fixtures.iter_mut().filter(|f| f.building == Some(b.id)) {
        (f.x, f.z) = rotate(f.x, f.z);
        let a = (f.x - cx) * b.angle.cos() + (f.z - cz) * b.angle.sin();
        let v = ((f.x - cx) * b.vx + (f.z - cz) * b.vz).clamp(-b.hv, b.hv);
        let shift = curve.map(a, v) - v;
        f.x += b.vx * shift;
        f.z += b.vz * shift;
        f.yaw += turn;
    }
    b.attached = false;
    b.style.side_steps = 0;
    let (lo, hi) = ground_under(&b.poly, site.height);
    b.floor_y = hi + 0.15;
    b.ground_y = lo;
    b.door_ground_y = (site.height)(b.door[0], b.door[1]);
}

// Workbenches and gardens can project well outside the old plot. Keep a
// walking line through each lane and a landing in front of every door.
fn clear_way(plan: &mut TownPlan) {
    let mut placed: Vec<(f64, f64, f64)> = Vec::new();
    plan.fixtures.retain_mut(|f| {
        if f.building.is_none() {
            return true;
        }
        let (x, z) = (f.x, f.z);
        let reach = fixture_solid(f.kind).map_or(0.45, |(a, b)| a.hypot(b));
        let nearby: Vec<_> = plan
            .buildings
            .iter()
            .filter(|b| (b.cx - x).hypot(b.cz - z) < b.hu.hypot(b.hv) + 12.)
            .collect();
        let polys: Vec<_> = nearby.iter().map(|b| &b.poly).collect();
        for i in 0..=96 {
            let (s, c) = (i as f64 * 2.4).sin_cos();
            let r = 0.65 * (i as f64).sqrt();
            f.x = x + r * c;
            f.z = z + r * s;
            if nearby
                .iter()
                .any(|b| flat::dist([b.door[0], b.door[1]], [f.x, f.z]) < reach + 1.25)
                || placed
                    .iter()
                    .any(|&(a, b, d)| flat::dist([a, b], [f.x, f.z]) < reach + d)
                || !fixture_clear(f, &polys, point_in_poly, dist_to_poly)
                || plan
                    .streets
                    .iter()
                    .any(|st| dist_to_line(&st.pts, f.x, f.z) < reach + 1.2)
            {
                continue;
            }
            placed.push((f.x, f.z, reach));
            return true;
        }
        false
    });
    for (i, f) in plan.fixtures.iter_mut().enumerate() {
        f.id = i;
    }
}
