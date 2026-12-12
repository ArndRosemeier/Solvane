//! Stone stringcourses, harbour standards and sailmakers' shades along the
//! market road. All three batches are prepared once by the town worker.
use super::{add_box, beam, chalk, compass, gold, quad, Art};
use engine::prelude::*;
use engine::settlement::building::{house_shape, WallSide};
use engine::settlement::town::{dist_to_line, BuildingKind, TownPlan};

mod shutters;

const FRONTAGES: usize = 40;

#[derive(Default)]
struct Street {
    stone: Mesh,
    oak: Mesh,
    canvas: Mesh,
}

pub(super) fn build(plan: &TownPlan, art: &mut Art) -> EngineResult<()> {
    let way = plan.harbour_way();
    let [cx, cz] = plan.centre;
    let distance = |x: f64, z: f64| {
        let market = (x - cx).hypot(z - cz);
        way.map_or(market, |s| market.min(dist_to_line(&s.pts, x, z)))
    };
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
        let shape = house_shape(b);
        let Some(g) = shape.storeys.first() else {
            continue;
        };
        let u = Vec3::new(b.angle.cos() as f32, 0., b.angle.sin() as f32);
        let v = Vec3::new(b.vx as f32, 0., b.vz as f32);
        let origin = Vec3::new(
            (b.cx - cx) as f32,
            (b.floor_y + g.y0) as f32,
            (b.cz - cz) as f32,
        );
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
            if width < 4. || d > 42. || (!front && d + 0.3 < score(mid + outward * 2.)) {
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
            if height - head < 0.55 {
                continue;
            }
            let seed = b.seed.rotate_left(7 * wall.id as u32);
            let blind = wall.opens.is_empty();
            let shade = !blind
                && head + 1.0 <= height
                && (front || d < 12. || (wall.id != WallSide::Back && seed % 3 == 0));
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

    let mut s = Street::default();
    fronts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut budget = shutters::Budget::default();
    for (_, frame, width, height, blind, shade, seed, upper) in fronts.into_iter().take(FRONTAGES) {
        s.cornice(frame, width, height)?;
        if blind {
            s.standard(frame, width, height, seed)?;
            for (index, (y, rise)) in upper.into_iter().enumerate() {
                budget.dress(&mut s, offset(frame, 0., y, 0.), width, rise, seed, index)?;
            }
        } else if shade && height >= 3.5 {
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
            if i < 2 || i + 2 >= h.edge.len() / 2 || shades.len() == 8 {
                continue;
            }
            let a = Vec2::new(back[0] as f32, back[1] as f32);
            let d = Vec2::new(front[0] as f32, front[1] as f32) - a;
            if d.length() < 10. {
                continue;
            }
            let dir = d.normalize();
            let p = a + dir * 0.73;
            if shades.iter().any(|q: &Vec2| q.distance(p) < 17.) {
                continue;
            }
            let clear = |x: f32| {
                let v = p + dir.perp() * x;
                let (x, z) = (v.x as f64, v.y as f64);
                !h.blocks_approach(x, z)
                    && h.floor(x, z) == Some(h.quay_y)
                    && engine::settlement::geom2::dist_point_poly_edge(&h.quay, x, z) > 0.42
            };
            if ![-2., -1., 0., 1., 2.].into_iter().all(clear) {
                continue;
            }
            let base =
                Place::new(p.x, h.quay_y as f32, p.y).with_yaw_deg(dir.x.atan2(dir.y).to_degrees());
            let frame =
                Mat4::from_translation(-Vec3::new(cx as f32, 0., cz as f32)) * base.to_matrix();
            s.sail_shade(frame, shades.len() as u32, |x, height, radius| {
                let mut pose = base;
                pose.position = base
                    .to_matrix()
                    .transform_point3(Vec3::new(x, height * 0.5, 0.12));
                art.solid(pose, Vec3::new(radius, height * 0.5, radius));
            })?;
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
    if s.stone.face_count() > 0 {
        s.stone
            .set_surface_material(SurfaceMaterial::STONE.with_variation(48., 5.));
        texture_layer(FacadeLayer::Limestone).apply_triplanar(&mut s.stone)?;
        art.add(s.stone, at);
    }
    if s.oak.face_count() > 0 {
        s.oak
            .set_surface_material(SurfaceMaterial::WOOD.with_variation(27., 8.));
        texture_layer(MedievalLayer::Oak).apply_triplanar(&mut s.oak)?;
        art.add(s.oak, at);
    }
    if s.canvas.face_count() > 0 {
        art.add(s.canvas, at);
    }
    Ok(())
}

fn offset(frame: Mat4, x: f32, y: f32, z: f32) -> Mat4 {
    frame * Mat4::from_translation(Vec3::new(x, y, z))
}

impl Street {
    /// Reuse the sailmakers' scalloped fabric on the landward edge.
    /// Draw both feet and register their solid from the same post centres.
    fn sail_shade(
        &mut self,
        f: Mat4,
        seed: u32,
        mut foot: impl FnMut(f32, f32, f32),
    ) -> EngineResult<()> {
        let width = 4.12;
        let h = 3.78;
        self.awning(f, width, h, seed + 2)?;
        let oak = rgb(94, 58, 36);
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
        for (y, rise, depth, tint) in [
            (h - 0.39, 0.22, 0.14, rgb(202, 167, 119)),
            (h - 0.17, 0.12, 0.29, chalk()),
            (h - 0.44, 0.06, 0.19, chalk()),
        ] {
            add_box(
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
                (0.03, h - 0.65, 0.37, 0.095, rgb(222, 198, 157)),
                (0.06, 0.36, 0.52, 0.12, chalk()),
                (h - 0.79, 0.18, 0.51, 0.17, rgb(209, 172, 129)),
                (h - 0.62, 0.18, 0.62, 0.25, chalk()),
            ] {
                add_box(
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
            rgb(76, 49, 32),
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
        let oak = rgb(100, 62, 37);
        let edge = h - 0.69;
        let reach = 1.48;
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
