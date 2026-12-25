//! Stone stringcourses, harbour standards and sailmakers' shades along the
//! market road. All three batches are prepared once by the town worker.
use super::{add_box, add_box_on_wall, beam, chalk, compass, gold, offset, quad, Art};
use engine::prelude::*;
use engine::settlement::building::{house_shape_in, WallSide};
use engine::settlement::town::{dist_to_line, BuildingKind, TownPlan};
use solvane_base::flat;

mod market;
mod shutters;

const FRONTAGES: usize = 40;

#[derive(Default)]
struct Street {
    saffron: bool,
    stone: Mesh,
    oak: Mesh,
    chips: Mesh,
    canvas: Mesh,
    amber: Mesh,
}

fn publish_wood(art: &mut Art, oak: Mesh, chips: Mesh, at: Place) -> EngineResult<()> {
    super::add_oak(art, oak, at)?;
    super::oak_part(art, chips, at, true)
}

pub(super) fn build(
    plan: &TownPlan,
    land: &solvane_areas::continent::Continent,
    art: &mut Art,
    saffron: bool,
) -> EngineResult<()> {
    let way = plan.harbour_way();
    let [cx, cz] = plan.centre;
    let distance = |x: f64, z: f64| {
        let market = (x - cx).hypot(z - cz);
        way.map_or(market, |s| market.min(dist_to_line(&s.pts, x, z)))
    };
    let mut s = Street {
        saffron,
        ..Street::default()
    };
    let mut market = market::Garden::new();
    if saffron {
        s.stalls(plan, land)?;
    }
    let mut fronts = Vec::new();
    for b in &plan.buildings {
        if !matches!(
            b.kind,
            BuildingKind::House
                | BuildingKind::Inn
                | BuildingKind::Bakery
                | BuildingKind::Workshop
                | BuildingKind::Smithy
                | BuildingKind::Hall
        ) || b.trade == "ruler"
            || distance(b.cx, b.cz) > 48. + b.hu.hypot(b.hv)
        {
            continue;
        }
        let shape = house_shape_in(plan, b);
        let Some(g) = shape.storeys.first() else {
            continue;
        };
        let (u, v) = crate::towns::architecture::plot_axes(b);
        let origin = Vec3::new(
            (b.cx - cx) as f32,
            (b.floor_y + g.y0) as f32,
            (b.cz - cz) as f32,
        );
        if saffron && distance(b.cx, b.cz) < 44. && !b.style.arcade {
            market.train(&mut s, b, &shape.storeys, origin, u, v)?;
        }
        // Rig the high sun shades to the upper wall plates of the market.
        // Leave the entire street open below, including each shop's own awning.
        if saffron && distance(b.cx, b.cz) < 36. && shape.hoist.is_none() && shape.balcony.is_none()
        {
            if let Some(top) = shape.storeys.last().filter(|t| t.y1 - g.y0 >= 5.4) {
                let width = (b.hu as f32 * 1.78).min(11.);
                let f = Mat4::from_translation(origin + v * top.front as f32)
                    * Mat4::from_rotation_y((-v.x).atan2(-v.z));
                let clear = [-0.5, 0., 0.5].into_iter().all(|side| {
                    let p = f.transform_point3(Vec3::new(side * width, 0., 2.05));
                    !plan.buildings.iter().any(|other| {
                        let (x, z) = (cx + p.x as f64 - other.cx, cz + p.z as f64 - other.cz);
                        b.id != other.id
                            && (x * other.vx + z * other.vz).abs() < other.hv + 1.6
                            && (z * other.vx - x * other.vz).abs() < other.hu + 0.6
                    })
                });
                if clear && width > 4.5 {
                    s.market_sail(f, width, (top.y1 - g.y0) as f32 - 0.33, b.seed)?;
                }
            }
        }
        for wall in &g.walls {
            let front = wall.id == WallSide::Front;
            if front
                && (b.style.arcade
                    || b.style.awning.is_some()
                    || shape.hoist.is_some()
                    || shape.balcony.is_some())
            {
                continue;
            }
            let outward = match wall.id {
                WallSide::Front => -v,
                WallSide::Right => u,
                WallSide::Back => v,
                WallSide::Left => -u,
            };
            let mid = origin
                + u * ((wall.a0 + wall.a1) * 0.5) as f32
                + v * ((wall.b0 + wall.b1) * 0.5) as f32;
            let width = (wall.a1 - wall.a0).hypot(wall.b1 - wall.b0) as f32;
            let score = |p: Vec3| distance(cx + p.x as f64, cz + p.z as f64);
            let d = score(mid);
            // Give the exposed ends of attached rows the same attention as shop fronts.
            if width < 4.
                || d > if saffron { 58. } else { 42. }
                || (!front && d + 0.3 < score(mid + outward * 2.))
            {
                continue;
            }
            let frame =
                Mat4::from_translation(mid) * Mat4::from_rotation_y(outward.x.atan2(outward.z));
            // Reject shared walls and tight alleys before extending a cloth overhang.
            let shared = [-0.5, 0., 0.5].into_iter().any(|t| {
                let p = frame.transform_point3(Vec3::new(t * (width - 1.1).min(5.76), 0., 0.9));
                plan.buildings.iter().any(|other| {
                    if other.id == b.id {
                        return false;
                    }
                    let (dx, dz) = (cx + p.x as f64 - other.cx, cz + p.z as f64 - other.cz);
                    (dx * other.vx + dz * other.vz).abs() < other.hv + 0.9
                        && (dz * other.vx - dx * other.vz).abs() < other.hu + 0.45
                })
            });
            if shared {
                continue;
            }
            let height = (g.y1 - g.y0) as f32;
            let head = wall.opens.iter().map(|o| o.t1 as f32).fold(0., f32::max);
            if height - head < if saffron { 0.39 } else { 0.55 } {
                continue;
            }
            let seed = b.seed.rotate_left(7 * wall.id as u32);
            let blind = wall.opens.is_empty();
            let shade = !blind
                && head + (if saffron { 0.55 } else { 1.0 }) <= height
                && (front || saffron || d < 12. || (wall.id != WallSide::Back && seed % 3 == 0));
            // The broad exposed ends of attached rows have no windows.
            // Reuse the street and neighbour tests above, including the
            // ground footprint. Each upper storey may jetty out farther.
            let mut upper = Vec::new();
            if blind && b.attached && matches!(wall.id, WallSide::Right | WallSide::Left) {
                for floor in shape.storeys.iter().skip(1).take(4) {
                    let Some(end) = floor.walls.iter().find(|end| end.id == wall.id) else {
                        continue;
                    };
                    if !end.opens.is_empty() || floor.timbered {
                        continue;
                    }
                    upper.push(((floor.y0 - g.y0) as f32, (floor.y1 - floor.y0) as f32));
                }
            }
            fronts.push((d, frame, width, height, blind, shade, seed, upper));
        }
    }

    fronts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut budget = shutters::Budget::default();
    for (_, frame, width, height, blind, shade, seed, upper) in fronts.into_iter().take(FRONTAGES) {
        s.cornice(frame, width, height)?;
        if blind {
            s.standard(frame, width, height, seed)?;
            for (index, (y, rise)) in upper.into_iter().enumerate() {
                budget.dress(&mut s, offset(frame, 0., y, 0.), width, rise, seed, index)?;
            }
        } else if shade && height >= if saffron { 3.15 } else { 3.5 } {
            s.awning(
                frame,
                (width - 1.1).min(4.2 + (seed % 4) as f32 * 0.52),
                height,
                seed,
            )?;
        }
    }
    // The backs of the quays are uneven. Leave the gangway and the
    // approach to every pier clear, even where the shore turns sharply.
    if let Some(h) = &plan.harbour {
        let mut shades = Vec::new();
        for (i, (back, front)) in h
            .back
            .chunks_exact(2)
            .zip(h.edge.chunks_exact(2))
            .enumerate()
        {
            if i < 2 || i + 2 >= h.edge.len() / 2 || shades.len() == if saffron { 14 } else { 8 } {
                continue;
            }
            let a = Vec2::new(back[0] as f32, back[1] as f32);
            let d = Vec2::new(front[0] as f32, front[1] as f32) - a;
            if d.length() < 10. {
                continue;
            }
            let dir = d.normalize();
            let p = a + dir * 0.73;
            if shades
                .iter()
                .any(|q: &Vec2| q.distance(p) < if saffron { 10.5 } else { 17. })
            {
                continue;
            }
            let clear = |x: f32| {
                let v = p + dir.perp() * x;
                let (x, z) = (v.x as f64, v.y as f64);
                !h.blocks_approach(x, z)
                    && h.floor(x, z) == Some(h.quay_y)
                    && engine::settlement::geom2::dist_point_poly_edge(&h.quay, x, z) > 0.42
            };
            let half = shade_width(saffron) * 0.5;
            if ![-half, -half * 0.5, 0., half * 0.5, half]
                .into_iter()
                .all(clear)
            {
                continue;
            }
            let base = Place::new(p.x, h.quay_y as f32, p.y).with_yaw_deg(flat::yaw_of(dir));
            let frame =
                Mat4::from_translation(-Vec3::new(cx as f32, 0., cz as f32)) * base.to_matrix();
            s.sail_shade(frame, shades.len() as u32, |x, height, radius| {
                let mut pose = base;
                pose.position = base
                    .to_matrix()
                    .transform_point3(Vec3::new(x, height * 0.5, 0.12));
                art.solid(pose, Vec3::new(radius, height * 0.5, radius));
            })?;
            if saffron {
                // Freight is admitted on the same flat pavement as
                // the canopy, away from fixture clearances and pier lanes.
                for (k, mut pose) in cargo_poses(base, shades.len()).into_iter().enumerate() {
                    let centre = pose.position;
                    if plan
                        .fixtures
                        .iter()
                        .any(|f| (f.x - centre.x as f64).hypot(f.z - centre.z as f64) < 2.9)
                        || ![-0.54, 0.54].into_iter().all(|u| {
                            [-0.54, 0.54].into_iter().all(|v| {
                                let c = pose.to_matrix().transform_point3(Vec3::new(u, 0., v));
                                !h.blocks_approach(c.x as f64, c.z as f64)
                                    && h.floor(c.x as f64, c.z as f64) == Some(h.quay_y)
                            })
                        })
                    {
                        continue;
                    }
                    let local = Mat4::from_translation(-Vec3::new(cx as f32, 0., cz as f32))
                        * pose.to_matrix();
                    let height = s.freight(local, shades.len() + k)?;
                    pose.position.y += height * 0.5;
                    art.solid(pose, Vec3::new(0.54, height * 0.5, 0.54));
                }
            }
            shades.push(p);
        }
        #[cfg(test)]
        eprintln!("Valenport quay shades {}", shades.len());
    }
    #[cfg(test)]
    eprintln!(
        "Port frontage faces stone {}, oak {}, cloth {}",
        s.stone.face_count(),
        s.oak.face_count(),
        s.canvas.face_count()
    );
    let at = Place::new(cx as f32, 0., cz as f32);
    market.publish(art, at)?;
    if s.stone.face_count() > 0 {
        crate::towns::landmarks::limestone(&mut s.stone)?;
        if saffron {
            use engine::settlement::{building::BuildingMat, draw::wall_growth};
            s.stone
                .set_growth(wall_growth(BuildingMat::Ashlar, 0.91, 0.8))?;
        }
        art.add(s.stone, at);
    }
    publish_wood(art, s.oak, s.chips, at)?;
    if s.amber.face_count() > 0 {
        s.amber.set_surface_material(SurfaceMaterial {
            emission: 2.6,
            ..SurfaceMaterial::DEFAULT
        });
        art.add(s.amber, at);
    }
    if s.canvas.face_count() > 0 {
        art.add(s.canvas, at);
    }
    Ok(())
}

// All four corners stay within 0.65 m of each local centre on both
// axes, even at 13 degrees. Keep the centre line of the quay open.
fn cargo_poses(base: Place, bay: usize) -> [Place; 3] {
    let side = if bay % 2 == 0 { 1. } else { -1. };
    let depths = [[1.04, 1.82, 1.35], [1.73, 1.12, 1.01], [1.28, 1.64, 0.93]];
    std::array::from_fn(|k| {
        let x = side * (3.15 - k as f32 * 1.34);
        let z = depths[bay % depths.len()][k];
        let mut pose = base;
        pose.position = base.to_matrix().transform_point3(Vec3::new(x, 0., z));
        pose.yaw_degrees += ((bay * 17 + k * 11) % 27) as f32 - 13.;
        pose
    })
}

fn shade_width(saffron: bool) -> f32 {
    if saffron {
        8.4
    } else {
        4.12
    }
}

impl Street {
    fn market_sail(&mut self, f: Mat4, width: f32, h: f32, seed: u32) -> EngineResult<()> {
        let reach = 2.7 + 0.28 * (seed % 4) as f32;
        let edge = |u: f32, t: f32| {
            Vec3::new(
                width * (u - 0.5),
                h - 0.94 * t - 0.56 * t * (1. - t) - 2.4 * u * (1. - u) * t,
                reach * t,
            )
        };
        for u in [0., 1.] {
            let at = |t| f.transform_point3(edge(u, t));
            beam(&mut self.oak, at(0.), at(1.), 0.152, rgb(215, 152, 90))?;
            beam(
                &mut self.oak,
                at(0.) - Vec3::Y * 1.72,
                at(0.78),
                0.107,
                rgb(238, 179, 128),
            )?;
            let light = edge(u, 1.);
            add_box(
                &mut self.amber,
                &(f * Mat4::from_translation(light - Vec3::Y * 0.45)),
                Vec3::new(0.23, 0.45, 0.23),
                rgb(255, 168, 56),
            )?;
        }
        for i in 0..12 {
            let a = i as f32 / 12.;
            let b = (i + 1) as f32 / 12.;
            let dye = match i {
                0 | 11 => gold(),
                1 | 10 => rgb(142, 46, 19),
                _ if i % 2 == 0 => rgb(231, 92, 36),
                _ => rgb(199, 67, 23),
            };
            for k in 0..4 {
                let s = k as f32 * 0.25;
                let t = s + 0.25;
                self.cloth(f, [edge(a, s), edge(b, s), edge(b, t), edge(a, t)], dye)?;
            }
            let drop = Vec3::Y * 0.29;
            self.cloth(
                f,
                [
                    edge(a, 1.),
                    edge(b, 1.),
                    edge(b, 1.) - drop,
                    edge(a, 1.) - drop,
                ],
                dye,
            )?;
            let hem = |u| f.transform_point3(edge(u, 1.) - drop);
            beam(&mut self.canvas, hem(a), hem(b), 0.06, gold())?;
        }
        Ok(())
    }

    fn freight(&mut self, f: Mat4, seed: usize) -> EngineResult<f32> {
        use crate::land::add_cylinder;
        let strap = rgb(89, 54, 38);
        // Frayed dunnage and chips trapped around the feet. Keep these
        // inside the admitted pavement, including on the last bay by a pier.
        for j in 0..17 {
            let a = (seed * 19 + j * 7) as f32 * 1.37;
            let (z, x) = a.sin_cos();
            let r = 0.47 / x.abs().max(z.abs());
            let chip = offset(f, x * r, 0., z * r) * Mat4::from_rotation_y(a * 2.7);
            add_box(
                &mut self.chips,
                &chip,
                Vec3::new(0.072 + 0.04 * x, 0.014 + 0.008 * z, 0.038),
                if j % 3 == 0 { rgb(209, 157, 89) } else { strap },
            )?;
        }
        if seed % 6 == 5 {
            // Canvas bolts on a slatted pallet, bound to stop them rolling.
            // Use the same admitted cargo footprint and report the full stack.
            for x in [-0.39, 0., 0.39] {
                add_box(
                    &mut self.oak,
                    &offset(f, x, 0., 0.),
                    Vec3::new(0.18, 0.105, 1.),
                    strap,
                )?;
            }
            for z in [-0.39, -0.13, 0.13, 0.39] {
                add_box(
                    &mut self.oak,
                    &offset(f, 0., 0.105, z),
                    Vec3::new(1.03, 0.068, 0.24),
                    rgb(215, 164, 112),
                )?;
            }
            let axis = f.transform_vector3(Vec3::Z);
            let dyes = [rgb(185, 68, 34), rgb(230, 171, 83), rgb(41, 126, 128)];
            for row in 0..3 {
                for j in 0..(3 - row) {
                    let x = (j as f32 + 0.5 * row as f32 - 1.) * 0.33;
                    let p = f.transform_point3(Vec3::new(x, 0.299 + row as f32 * 0.286, 0.));
                    let dye = dyes[(seed / 3 + j + row) % dyes.len()];
                    for (r, len, z, c) in [
                        (0.162, 0.91, 0., dye),
                        (0.045, 0.96, 0., strap),
                        (0.167, 0.045, -0.31, gold()),
                        (0.167, 0.045, 0.31, gold()),
                    ] {
                        self.canvas.append_translated(
                            &Mesh::cylinder(p + axis * z, axis, r, len, 10, c)?,
                            Vec3::ZERO,
                        )?;
                    }
                }
            }
            return Ok(1.04);
        }
        if seed % 3 == 0 {
            for (y, rise, w) in [(0., 1.28, 0.87), (0.14, 1.0, 0.94), (0.33, 0.62, 1.01)] {
                add_cylinder(
                    &mut self.oak,
                    &offset(f, 0., y, 0.),
                    Vec3::new(w, rise, w),
                    rgb(245, 209, 162),
                )?;
            }
            for (y, d) in [(0.04, 0.91), (0.26, 0.98), (0.76, 1.05), (1.11, 0.99)] {
                add_cylinder(
                    &mut self.canvas,
                    &offset(f, 0., y, 0.),
                    Vec3::new(d, 0.09, d),
                    strap,
                )?;
            }
            // The rope is wound on the lid, never loose across the walking lane.
            if seed % 2 == 0 {
                for j in 0..40 {
                    let end = |k: usize| {
                        let a = k as f32 * std::f32::consts::TAU / 12.;
                        let r = 0.118 + k as f32 * 0.0061;
                        f.transform_point3(Vec3::new(r * a.cos(), 1.313, r * a.sin()))
                    };
                    beam(
                        &mut self.canvas,
                        end(j),
                        end(j + 1),
                        0.063,
                        rgb(182, 134, 74),
                    )?;
                }
                return Ok(1.345);
            }
            return Ok(1.28);
        }
        let count = if seed % 3 == 1 { 2 } else { 1 };
        for n in 0..count {
            // Sit a smaller, cross-loaded case on the lower battens.
            let f = if n == 0 {
                f
            } else {
                let yaw = if seed % 2 == 0 { 0.21 } else { -0.15 };
                offset(f, 0.054, 0.998, -0.033)
                    * Mat4::from_rotation_y(yaw)
                    * Mat4::from_scale(Vec3::splat(0.77))
            };
            for k in -2..=2 {
                add_box(
                    &mut self.oak,
                    &offset(f, k as f32 * 0.191, 0., 0.),
                    Vec3::new(0.186, 0.96, 0.935),
                    [rgb(238, 204, 165), rgb(195, 141, 91), rgb(223, 175, 118)]
                        [(seed + (k + 2) as usize + n) % 3],
                )?;
            }
            for d in [-0.41, 0.41] {
                add_box(
                    &mut self.canvas,
                    &offset(f, d, -0.006, 0.),
                    Vec3::new(0.082, 0.983, 0.98),
                    strap,
                )?;
                add_box(
                    &mut self.canvas,
                    &offset(f, 0., 0.467 + d, 0.),
                    Vec3::new(1.03, 0.113, 1.02),
                    if n == 0 { gold() } else { rgb(56, 131, 119) },
                )?;
                let pt = |x, h| f.transform_point3(Vec3::new(x, h, d.signum() * 0.49));
                beam(
                    &mut self.oak,
                    pt(-0.4, 0.11),
                    pt(0.4, 0.87),
                    0.09,
                    rgb(255, 224, 182),
                )?;
            }
        }
        Ok(if count == 2 {
            0.998 + 0.77 * 0.99
        } else {
            0.99
        })
    }

    /// Reuse the sailmakers' scalloped fabric on the landward edge.
    /// Draw both feet and register their solid from the same post centres.
    fn sail_shade(
        &mut self,
        f: Mat4,
        seed: u32,
        mut foot: impl FnMut(f32, f32, f32),
    ) -> EngineResult<()> {
        let width = shade_width(self.saffron);
        let h = if self.saffron {
            4.65 + (seed % 3) as f32 * 0.4
        } else {
            3.78
        };
        self.awning(f, width, h, seed + 2)?;
        let oak = rgb(178, 143, 121);
        let at = |x, y| f.transform_point3(Vec3::new(x, y, 0.12));
        let span = width * 0.5 - 0.12;
        beam(
            &mut self.oak,
            at(-span, h - 0.32),
            at(span, h - 0.32),
            0.13,
            oak,
        )?;
        for x in [-span, span] {
            let mount = |y| offset(f, x, y, 0.12);
            let radius = 0.23;
            foot(x, h, radius);
            for (bottom, height, r) in [(0., 0.16, radius), (0.16, 0.43, 0.18), (0.59, 0.09, 0.21)]
            {
                add_box(
                    &mut self.stone,
                    &mount(bottom),
                    Vec3::new(r * 2., height, r * 2.),
                    chalk(),
                )?;
            }
            add_box(
                &mut self.oak,
                &mount(0.68),
                Vec3::new(0.17, h - 0.68, 0.17),
                oak,
            )?;
            beam(
                &mut self.oak,
                at(x, 2.67),
                at(x * 0.64, h - 0.32),
                0.09,
                oak,
            )?;
            for y in [0.71, 2.76, 3.63] {
                add_box(
                    &mut self.canvas,
                    &mount(y),
                    Vec3::new(0.21, 0.08, 0.21),
                    gold(),
                )?;
            }
        }
        if self.saffron {
            // The counterweight roof and the awning share the same two uprights.
            // Keep the full bay open for walkers, including the ramp to town.
            let apex = Vec3::new(0., h + [1.67, 0.9, 2.1, 1.2][seed as usize % 4], 0.12);
            // A rope of triangular shipping pennants seen below the sail.
            let line = |t: f32| Vec3::new(span * (2. * t - 1.), h - 0.8 - 1.6 * t * (1. - t), 0.14);
            for k in 0..12 {
                let a = line(k as f32 / 12.);
                let b = line((k + 1) as f32 / 12.);
                let tip = a.lerp(b, 0.5) + Vec3::new(0.13, -0.51, 0.08);
                beam(
                    &mut self.oak,
                    f.transform_point3(a),
                    f.transform_point3(b),
                    0.041,
                    oak,
                )?;
                let dye = match (k + seed) % 4 {
                    0 => gold(),
                    1 => rgb(227, 172, 78),
                    2 => rgb(59, 136, 137),
                    _ => rgb(197, 62, 28),
                };
                self.cloth(
                    f,
                    [a.lerp(b, 0.12), a.lerp(b, 0.88), tip + Vec3::X * 0.022, tip],
                    dye,
                )?;
            }
            for sign in [-1., 1.] {
                let edge = Vec3::new(sign * (span + 0.38), h - 0.18, 0.12);
                let ridge = |p: Vec3, z: f32| f.transform_point3(p + Vec3::Z * z);
                for z in [-1.52, 0., 1.52] {
                    beam(&mut self.oak, ridge(edge, z), ridge(apex, z), 0.21, oak)?;
                    beam(
                        &mut self.oak,
                        ridge(edge, z),
                        at(0., h - 0.31) + f.transform_vector3(Vec3::Z * z),
                        0.145,
                        oak,
                    )?;
                }
                for k in 0..5 {
                    let a = k as f32 * 0.6 - 1.5;
                    let off = Vec3::Z * a;
                    let step = Vec3::Z * 0.60;
                    self.cloth(
                        f,
                        [edge + off, edge + off + step, apex + off + step, apex + off],
                        if seed % 3 == 1 {
                            if k % 2 == 0 {
                                rgb(165, 68, 31)
                            } else {
                                rgb(189, 77, 43)
                            }
                        } else if k % 2 == 0 {
                            rgb(49, 121, 112)
                        } else {
                            rgb(45, 99, 94)
                        },
                    )?;
                    beam(
                        &mut self.canvas,
                        ridge(edge, a),
                        ridge(apex, a),
                        0.067,
                        gold(),
                    )?;
                }
                beam(
                    &mut self.oak,
                    ridge(edge, -1.62),
                    ridge(edge, 1.62),
                    0.24,
                    oak,
                )?;
                let x = sign * span;
                for z in [-1.43, 1.43] {
                    beam(&mut self.oak, at(x, h - 1.3), ridge(edge, z), 0.145, oak)?;
                }
                let light = |y| offset(f, x, h + y, 2.92);
                beam(
                    &mut self.oak,
                    at(x, h - 0.39),
                    light(-0.4).transform_point3(Vec3::ZERO),
                    0.12,
                    oak,
                )?;
                add_box(
                    &mut self.canvas,
                    &light(-0.99),
                    Vec3::new(0.074, 0.61, 0.074),
                    gold(),
                )?;
                add_box(
                    &mut self.amber,
                    &light(-1.51),
                    Vec3::new(0.39, 0.56, 0.39),
                    rgb(255, 154, 42),
                )?;
                for y in [-1.56, -0.98] {
                    add_box(
                        &mut self.canvas,
                        &light(y),
                        Vec3::new(0.55, 0.105, 0.55),
                        gold(),
                    )?;
                }
            }
            beam(
                &mut self.canvas,
                f.transform_point3(apex - Vec3::Z * 1.72),
                f.transform_point3(apex + Vec3::Z * 1.72),
                0.23,
                gold(),
            )?;
        }
        // A forked wind pennant on one post, catching the sea breeze.
        let side = if seed % 2 == 0 { 1. } else { -1. };
        let x = span * side;
        beam(&mut self.oak, at(x, h), at(x, h + 1.23), 0.062, oak)?;
        add_box(
            &mut self.canvas,
            &offset(f, x, h + 1.2, 0.12),
            Vec3::splat(0.12),
            gold(),
        )?;
        for i in 0..6 {
            for sign in [-1., 1.] {
                let point = |j: i32, edge: f32| {
                    let t = j as f32 / 6.;
                    let u = t * (1.42 + 0.51 * edge);
                    Vec3::new(
                        x - side * u,
                        h + 0.79 - 0.14 * t + sign * edge * (0.29 - 0.15 * t),
                        0.12 + 0.14 * (u * 4.).sin(),
                    )
                };
                self.cloth(
                    f,
                    [
                        point(i, 0.),
                        point(i + 1, 0.),
                        point(i + 1, 1.),
                        point(i, 1.),
                    ],
                    if i == 0 { gold() } else { rgb(169, 39, 48) },
                )?;
            }
        }
        Ok(())
    }

    fn cornice(&mut self, f: Mat4, w: f32, h: f32) -> EngineResult<()> {
        // The chalk strings wrap the band's ends, which stop short of the corners.
        for (y, rise, depth, tint, w) in [
            (h - 0.39, 0.22, 0.14, rgb(202, 167, 119), w - 0.02),
            (h - 0.15, 0.12, 0.29, chalk(), w + 0.02),
            (h - 0.455, 0.075, 0.19, chalk(), w + 0.02),
        ] {
            add_box_on_wall(
                &mut self.stone,
                &offset(f, 0., y, 0.5 * depth - 0.02),
                Vec3::new(w, rise, depth),
                tint,
            )?;
        }
        let n = (w / 0.55).round().min(28.) as usize;
        for i in 0..n {
            let x = w * ((i as f32 + 0.5) / n as f32 - 0.5);
            add_box(
                &mut self.stone,
                &offset(f, x, h - 0.365, 0.158),
                Vec3::new(0.15, 0.19, 0.122),
                chalk(),
            )?;
        }
        Ok(())
    }

    fn standard(&mut self, f: Mat4, w: f32, h: f32, seed: u32) -> EngineResult<()> {
        let n = (w / 4.).round().clamp(1., 5.) as usize;
        for i in 0..=n {
            let x = (w - 0.8) * (i as f32 / n as f32 - 0.5);
            if x.abs() < 1. {
                continue;
            }
            for (bottom, rise, width, depth, tint) in [
                // (Clear of the houses' plinths, 6 to 7.4 cm out.)
                (0.03, h - 0.65, 0.37, 0.112, rgb(222, 198, 157)),
                (0.06, 0.36, 0.52, 0.135, chalk()),
                (h - 0.79, 0.18, 0.51, 0.17, rgb(209, 172, 129)),
                (h - 0.62, 0.18, 0.62, 0.25, chalk()),
            ] {
                add_box_on_wall(
                    &mut self.stone,
                    &offset(f, x, bottom, depth * 0.5 - 0.025),
                    Vec3::new(width, rise, depth),
                    tint,
                )?;
            }
        }
        // Break up rows of identical flags with cascades of bougainvillea.
        if seed.count_ones() % 3 == 0 {
            return super::blossom(
                &mut self.canvas,
                offset(f, 0., h - 0.32, 0.16),
                h - 0.9,
                seed,
            );
        }
        let top = h - 0.55;
        add_box(
            &mut self.oak,
            &offset(f, 0., top - 0.05, 0.065),
            Vec3::new(1.86, 0.1, 0.16),
            rgb(144, 125, 111),
        )?;
        for sign in [-1., 1.] {
            add_box(
                &mut self.canvas,
                &offset(f, sign * 0.93, top - 0.07, 0.09),
                Vec3::splat(0.14),
                gold(),
            )?;
            let a = Vec3::new(0., top, 0.105);
            let b = Vec3::new(sign * 0.72, top, 0.105);
            let c = Vec3::new(sign * 0.72, 0.51, 0.086);
            let d = Vec3::new(0., 1.02, 0.086);
            let wine = if sign > 0. {
                rgb(140, 32, 49)
            } else {
                rgb(122, 27, 41)
            };
            quad(&mut self.canvas, &f, [a, b, c, d], Vec3::Z, wine)?;
            let hem = offset(f, 0., 0., 0.008);
            quad(
                &mut self.canvas,
                &hem,
                [b, b.lerp(a, 0.055), c.lerp(d, 0.055), c],
                Vec3::Z,
                gold(),
            )?;
            quad(
                &mut self.canvas,
                &hem,
                [d, c, c + Vec3::Y * 0.05, d + Vec3::Y * 0.05],
                Vec3::Z,
                gold(),
            )?;
        }
        compass(&mut self.canvas, &offset(f, 0., top - 0.87, 0.118), 0.54)
    }

    // The hem and its underside both show from the player's camera.
    fn cloth(&mut self, f: Mat4, p: [Vec3; 4], color: Color) -> EngineResult<()> {
        let n = (p[1] - p[0]).cross(p[3] - p[0]);
        quad(&mut self.canvas, &f, p, n, color)?;
        quad(&mut self.canvas, &f, p, -n, color)
    }

    fn awning(&mut self, f: Mat4, width: f32, h: f32, seed: u32) -> EngineResult<()> {
        let half = width * 0.5;
        let oak = rgb(188, 153, 126);
        let edge = h - 0.69;
        let reach = if self.saffron && width > 8. {
            3.68
        } else {
            1.48
        };
        let at = |x, y, z| f.transform_point3(Vec3::new(x, y, z));
        for x in [-half + 0.12, half - 0.12] {
            beam(
                &mut self.oak,
                at(x, edge - 0.12, 0.),
                at(x, edge - 0.12, reach),
                0.09,
                oak,
            )?;
            beam(
                &mut self.oak,
                at(x, edge - 0.12, 0.12),
                at(x, h - 0.28, 0.12),
                0.14,
                oak,
            )?;
            beam(
                &mut self.oak,
                at(x, h - 0.38, 0.1),
                at(x, edge - 0.12, 1.08),
                0.075,
                oak,
            )?;
            add_box(
                &mut self.canvas,
                &offset(f, x, edge - 0.19, reach),
                Vec3::splat(0.14),
                gold(),
            )?;
        }
        let count = (width / 0.8).round() as usize;
        let bay = width / count as f32;
        let (dark, light) = match seed % 5 {
            0 | 1 if self.saffron => (rgb(168, 48, 30), rgb(215, 72, 39)),
            _ if self.saffron => (rgb(201, 77, 29), rgb(238, 116, 46)),
            0 => (rgb(136, 44, 55), rgb(155, 52, 62)),
            1 => (rgb(35, 62, 87), rgb(43, 75, 105)),
            _ => (rgb(13, 86, 91), rgb(21, 101, 103)),
        };
        for i in 0..count {
            let x = -half + i as f32 * bay;
            let dye = if i % 2 == 0 { dark } else { light };
            let sail = |t: f32| Vec3::new(x, h - 0.3 - 0.39 * t - 0.32 * t * (1. - t), reach * t);
            let across = Vec3::X * bay;
            for k in 0..3 {
                let a = sail(k as f32 / 3.);
                let b = sail((k + 1) as f32 / 3.);
                self.cloth(f, [a, b, b + across, a + across], dye)?;
            }
            // Woven gold edging follows each scallop, even from underneath.
            for k in 0..4 {
                let lip = |t: f32| {
                    let p = sail(1.) + across * t;
                    (p, p - Vec3::Y * (0.085 + 0.39 * t * (1. - t)))
                };
                let (a, b) = lip(k as f32 * 0.25);
                let (d, c) = lip((k + 1) as f32 * 0.25);
                self.cloth(f, [a, b, c, d], dye)?;
                let drop = Vec3::Y * 0.034;
                self.cloth(f, [b, b - drop, c - drop, c], gold())?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn promenade_shades_only_need_two_feet_and_leave_headroom() {
        let mut s = Street::default();
        let mut feet = Vec::new();
        s.sail_shade(Mat4::IDENTITY, 1, |x, h, r| feet.push((x, h, r)))
            .unwrap();
        assert_eq!(feet.len(), 2);
        for (x, h, r) in feet {
            assert!(x.abs() - r > 1.65 && h > 3.5);
        }
        let (low, high) = s.canvas.bounds().unwrap();
        assert!(low.y > 0.69 && high.y > 5.0);
        assert!(s.canvas.face_count() < 260);
    }

    #[test]
    fn market_sails_keep_the_shopfront_clear() {
        let mut s = Street::default();
        s.market_sail(Mat4::IDENTITY, 11., 5.07, 3).unwrap();
        for m in [&s.canvas, &s.amber, &s.oak] {
            let (lo, hi) = m.bounds().unwrap();
            assert!(lo.y > 3.1 && hi.z < 3.75);
        }
    }

    #[test]
    fn cargo_keeps_clear_of_its_neighbours_and_shade_posts() {
        for bay in 0..54 {
            let poses = cargo_poses(Place::new(0., 0., 0.), bay);
            let mut last = f32::INFINITY;
            for pose in poses {
                let mut near = last;
                for u in [-0.54, 0.54] {
                    for v in [-0.54, 0.54] {
                        let p = pose.to_matrix().transform_point3(Vec3::new(u, 0., v));
                        assert!(p.x.abs() < last && p.x.abs() < shade_width(true) * 0.5 - 0.35);
                        assert!(p.z > 0. && p.z < 2.5);
                        near = near.min(p.x.abs());
                    }
                }
                last = near;
            }
        }
    }

    #[test]
    fn freight_matches_the_solid_and_stays_below_the_lamps() {
        for seed in 0..6 {
            let mut s = Street {
                saffron: true,
                ..Street::default()
            };
            let h = s.freight(Mat4::IDENTITY, seed).unwrap();
            for mesh in [&s.oak, &s.canvas] {
                let (lo, hi) = mesh.bounds().unwrap();
                assert!(
                    lo.y >= -0.01
                        && hi.y <= h + 0.01
                        && hi.x <= 0.54
                        && lo.x >= -0.54
                        && hi.z <= 0.54
                        && lo.z >= -0.54
                );
            }
            s.sail_shade(Mat4::IDENTITY, seed as u32, |_, _, _| {})
                .unwrap();
            assert!(s.amber.bounds().unwrap().0.y > h + 1.);
        }
    }

    #[test]
    fn merchant_shades_clear_the_street_and_fit_two_small_batches() {
        let mut s = Street::default();
        s.awning(Mat4::IDENTITY, 5.76, 3.5, 2).unwrap();
        for m in [&s.oak, &s.canvas] {
            let (low, high) = m.bounds().unwrap();
            assert!(low.y > 2.55 && high.y < 3.5);
            assert!(low.z >= -0.06 && high.z < 1.6);
            assert!(m.face_count() < 400);
        }
    }

    #[test]
    fn reliefs_on_blind_walls_stay_close_to_the_stone() {
        let mut s = Street::default();
        s.standard(Mat4::IDENTITY, 16., 3.5, 1).unwrap();
        s.cornice(Mat4::IDENTITY, 16., 3.5).unwrap();
        for m in [&s.oak, &s.stone, &s.canvas] {
            let (low, high) = m.bounds().unwrap();
            assert!(low.z >= -0.04 && high.z <= 0.28);
            assert!(low.y >= 0. && high.y < 3.5);
            assert!(m.face_count() < 450);
        }
    }
}
