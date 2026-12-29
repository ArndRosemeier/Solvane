//! Faceted glass, opaque cut edges and independent physical support. All
//! preparation happens on the town worker, including signs and collision.
use super::*;
use crate::towns::{
    canopy,
    landmarks::{Art, TownMaterials},
    Here,
};
use canopy::carving::{bend, hoop, rib, shard, tapered};
use engine::solids::Solid;
use std::f32::consts::TAU;
mod household;
mod silhouette;
use silhouette::glaze;

fn gold() -> Color {
    rgb(204, 155, 88)
}
fn milk() -> Color {
    rgb(154, 189, 206)
}
fn deep() -> Color {
    rgb(34, 45, 70)
}
fn light() -> Color {
    rgb(255, 215, 141)
}
fn vec(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn at(p: Vec3) -> Place {
    Place::new(p.x, p.y, p.z)
}
fn line(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, c: Color) -> EngineResult<()> {
    let d = b - a;
    m.append_translated(
        &Mesh::cylinder((a + b) * 0.5, d.normalize(), r, d.length(), 8, c)?,
        Vec3::ZERO,
    )
}
fn jewel(m: &mut Mesh, p: Vec3, r: f32, c: Color) -> EngineResult<()> {
    m.append_translated(&Mesh::ball(p, r, c)?, Vec3::ZERO)
}

#[derive(Default)]
struct Cut {
    stone: Mesh,
    metal: Mesh,
    panes: Mesh,
    glow: Mesh,
    veils: Mesh,
    signs: Vec<(Mesh, Place)>,
    lamps: Vec<Vec3>,
    boxes: Vec<(Place, Vec3)>,
}

/// Mutate only via Build::prepare and Build::spawn_some.
#[derive(engine_shelf::Keep)]
pub(in crate::towns) struct Build {
    origin: Place,
    boxes: Vec<(Place, Vec3)>,
    opaque: Vec<(PreparedMesh, Place)>,
    glass: Vec<(PreparedMesh, Place)>,
    veils: Option<PreparedMesh>,
    /// What carries a walker up the arch and round Ada's room, and whether
    /// it is seen: her own floors lie on it (`ada_room`).
    arch: Vec<(PreparedMesh, Place, bool)>,
    lamps: Vec<Vec3>,
}

impl Build {
    pub(in crate::towns) fn prepare(h: &Palace) -> EngineResult<Self> {
        let mut cut = Cut::default();
        for (&key, d) in &h.decks {
            cut.deck(d, h.source.rooms.get(key).map(String::as_str), key)?;
        }
        for f in &h.walks {
            cut.stair(f)?;
        }
        for w in &h.wells {
            canopy::wells::column(w, h.origin, &mut cut.glow, &mut cut.veils)?;
        }
        cut.furnish(h)?;
        cut.household(h)?;
        cut.stone.set_surface_material(SurfaceMaterial {
            metallic: 0.39,
            roughness: 0.14,
            ..Default::default()
        });
        cut.metal.set_surface_material(SurfaceMaterial {
            metallic: 0.72,
            roughness: 0.22,
            ..Default::default()
        });
        cut.glow.set_surface_material(SurfaceMaterial {
            emission: 1.24,
            ..Default::default()
        });
        let split = |m: Mesh, size| {
            m.spatial_parts(size, 0.)
                .into_iter()
                .map(|(p, part, _)| (part.prepare(), at(h.origin + p)))
                .collect::<Vec<_>>()
        };
        let mut opaque = split(cut.metal, 48.);
        opaque.extend(split(cut.glow, 48.));
        opaque.extend(cut.signs.into_iter().map(|(m, mut place)| {
            place.position += h.origin;
            (m.prepare(), place)
        }));
        opaque.extend(split(cut.stone, 48.));
        for (p, _) in &mut cut.boxes {
            p.position += h.origin;
        }
        let mut glass = split(cut.panes, 22.);
        let span = h.arch();
        let (shell, frame, lights) = span.parts()?;
        let place = span.place();
        opaque.extend(frame.into_iter().map(|m| (m, place)));
        glass.extend(lights.into_iter().map(|m| (m, place)));
        cut.boxes.extend(span.barriers());
        Ok(Self {
            lamps: cut.lamps,
            origin: at(h.origin),
            opaque,
            boxes: cut.boxes,
            glass,
            veils: Some(cut.veils.prepare()),
            arch: vec![(shell, place, true), (span.ground()?, at(span.room()), false)],
        })
    }

    pub(in crate::towns) fn cover(
        &self,
    ) -> impl Iterator<Item = engine::settlement::solids::SolidBox> + '_ {
        Art::boxes(&self.boxes)
    }

    pub(in crate::towns) fn spawn_some(
        &mut self,
        world: &mut World,
        here: &mut Here,
        materials: &mut TownMaterials,
    ) -> EngineResult<bool> {
        if !self.arch.is_empty() {
            for c in self.lamps.drain(..) {
                here.effects.light(
                    world,
                    Lamp::point(self.origin.position + c, light(), 4.2, 8.5).flicker(0.06),
                )?;
            }
            for (m, p, seen) in self.arch.drain(..) {
                let id = world.place_prepared(m, p)?;
                world.add_body(id, Body::fixed().shape(BodyShape::Mesh))?;
                world.set_unseen(id, !seen)?;
                here.spawned.panes.push(id);
            }
        }
        if !self.boxes.is_empty() {
            let mut solids = Vec::new();
            for (p, half) in self.boxes.drain(..) {
                if p.pitch_degrees == 0. {
                    solids.push(Solid::cuboid(p.position, half, p.yaw_degrees));
                } else {
                    here.spawned.solids.push(world.add_collider_box(p, half)?);
                }
            }
            here.spawned.bodies.push(world.add_solids(solids)?);
            return Ok(false);
        }
        for _ in 0..8 {
            if let Some((m, p)) = self.opaque.pop() {
                let id = world.place_prepared(m, p)?;
                world.set_exterior(id, true)?;
                here.spawned.panes.push(id);
            } else if let Some((m, p)) = self.glass.pop() {
                let material = materials.glass(world)?;
                here.shine(world, m, p, material)?;
            } else if let Some(m) = self.veils.take() {
                let id = materials.well_light(world)?;
                here.shine(world, m, self.origin, id)?;
                world.set_passable(*here.spawned.panes.last().unwrap(), true)?;
            } else {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl Cut {
    fn solid(&mut self, p: Vec3, size: Vec3) {
        self.boxes.push((at(p), size * 0.5));
    }
    fn slab(&mut self, p: Vec3, span: Vec3, c: Color) -> EngineResult<()> {
        let center = p - Y * 0.24;
        let size = span + Y * 0.48;
        self.solid(center, size);
        self.stone.add_box(center, size - vec(0.006, 0., 0.006), c)
    }
    // Crown glass distinguishes flat sheets (u=2..3) from cut gems.
    // Keep an edge glint on the leading, never across a whole window.
    fn pane(&mut self, points: [Vec3; 4], c: Color) -> EngineResult<()> {
        let normal = (points[1] - points[0])
            .cross(points[3] - points[0])
            .normalize();
        let mut ids = Vec::new();
        for (p, uv) in points
            .into_iter()
            .zip([[2., 0.], [3., 0.], [3., 1.], [2., 1.]])
        {
            let id = self.panes.add_point(p)?;
            self.panes.set_point_normal(id, normal)?;
            self.panes.set_point_color(id, c)?;
            self.panes.set_point_uv(id, uv)?;
            ids.push(id);
        }
        self.panes.add_face(&ids)?;
        ids.reverse();
        self.panes.add_face(&ids)
    }

    fn deck(&mut self, d: &Deck, room: Option<&str>, key: &str) -> EngineResult<()> {
        let p = d.center;
        let half = d.half;
        let tint = glaze(key);
        for &(top, span) in &d.slabs {
            let floor = match key {
                "kitchen" | "suite" | "pantry" => rgb(104, 88, 84),
                "garden" | "roses" => rgb(55, 98, 105),
                "library" | "index" => rgb(74, 66, 103),
                _ if room.is_some() => rgb(53, 66, 91),
                _ => rgb(133, 160, 181),
            };
            self.slab(top, span, floor)?;
        }
        for dir in [X, -X, Z, -Z] {
            let along = dir.cross(Y);
            let edge = p + half * dir;
            let w = half.dot(along.abs());
            if d.exits.contains(&dir) {
                for s in [-1., 1.] {
                    self.wall(
                        edge + along * s * HALF,
                        edge + along * s * w,
                        room.is_some(),
                        tint,
                    )?;
                }
                if let Some(name) = room {
                    self.door(edge, dir, name)?;
                }
            } else {
                self.wall(edge - along * w, edge + along * w, room.is_some(), tint)?;
            }
        }
        if room.is_some() {
            self.roof(d, key, tint)?;
        } else if d.slabs.len() == 1 {
            self.pendant(d, 5.)?;
            self.newels(d)?;
        }
        Ok(())
    }

    fn wall(&mut self, a: Vec3, b: Vec3, enclosed: bool, tint: Color) -> EngineResult<()> {
        let span = (b - a).abs();
        let top = if enclosed { 8. } else { 1.28 };
        self.solid((a + b) * 0.5 + Y * top * 0.5, span + vec(0.12, top, 0.12));
        let n = (a.distance(b) / 4.3).ceil() as usize;
        for i in 0..n {
            let l = a.lerp(b, i as f32 / n as f32);
            let r = a.lerp(b, (i + 1) as f32 / n as f32);
            self.pane([l + Y * 0.09, r + Y * 0.09, r + Y * top, l + Y * top], tint)?;
            line(&mut self.stone, l - Y * 0.45, l + Y * top, 0.117, milk())?;
            if enclosed {
                self.lancet(l, r, 8.)?;
                line(&mut self.metal, l + Y * 7.98, r + Y * 7.98, 0.138, gold())?;
            }
        }
        for y in [0.09, 1.21] {
            line(&mut self.metal, a + Y * y, b + Y * y, 0.086, gold())?;
        }
        line(&mut self.stone, a - Y * 0.24, b - Y * 0.24, 0.27, deep())
    }

    fn door(&mut self, p: Vec3, out: Vec3, title: &str) -> EngineResult<()> {
        let side = out.cross(Y);
        for s in [-1., 1.] {
            let foot = p + side * s * HALF;
            line(&mut self.stone, foot, foot + Y * 5.8, 0.22, milk())?;
            line(
                &mut self.metal,
                foot + Y * 5.65,
                p + Y * 7.94,
                0.165,
                gold(),
            )?;
            line(
                &mut self.glow,
                foot + Y * 1.6 + out * 0.22,
                foot + Y * 3. + out * 0.22,
                0.073,
                light(),
            )?;
        }
        self.stone.add_box(
            p + Y * 4.68,
            side.abs() * 5.28 + Y * 0.94 + out.abs() * 0.22,
            deep(),
        )?;
        self.sign(p + Y * 4.68, out, title)
    }
    fn sign(&mut self, p: Vec3, out: Vec3, title: &str) -> EngineResult<()> {
        let mut text =
            Inscription::new(SignFont::Noble, 4.91, 0.58).raised(title, 0.028, light())?;
        text.set_surface_material(SurfaceMaterial {
            emission: 0.55,
            ..Default::default()
        });
        let r = if out == -Z {
            Quat::from_rotation_y(std::f32::consts::PI)
        } else {
            Quat::from_rotation_arc(Z, out)
        };
        self.signs
            .push((text, at(p + out * 0.126).with_rotation(r)));
        Ok(())
    }

    // Individual roof lines and the belfry share the passenger deck survey.

    fn star(&mut self, p: Vec3, r: f32) -> EngineResult<()> {
        let at =
            |i: f32, d| p + Y * 0.028 + vec((i * TAU / 13.).sin(), 0., (i * TAU / 13.).cos()) * d;
        for i in 0..13 {
            let a = i as f32;
            line(&mut self.metal, at(a, r), at(a + 1., r), 0.034, gold())?;
            line(
                &mut self.metal,
                at(a, r),
                at(a + 0.5, r * 0.53),
                0.025,
                gold(),
            )?;
            line(
                &mut self.metal,
                at(a + 0.5, r * 0.53),
                at(a + 1., r),
                0.025,
                gold(),
            )?;
        }
        Ok(())
    }

    fn stair(&mut self, f: &Flight) -> EngineResult<()> {
        let side = f.dir.cross(Y);
        let rise = f.end.y - f.start.y;
        let step = f.run / f.count as f32;
        let tint = if f.start.y.min(f.end.y) < 36. {
            rgb(102, 127, 163)
        } else {
            rgb(183, 181, 156)
        };
        let mid = (f.start + f.end) * 0.5;
        // A single continuous support per flight keeps the capsule clear of
        // the next riser even when feet round to different world coordinates.
        let pitch = -(rise / f.run).atan();
        let up = Y * pitch.cos() + f.dir * pitch.sin();
        let body = at(mid - up * 0.24)
            .with_yaw_deg(solvane_base::flat::yaw_of(f.dir))
            .with_pitch_deg(pitch.to_degrees());
        self.boxes
            .push((body, vec(HALF, 0.24, f.start.distance(f.end) * 0.5 + 0.015)));
        for i in 0..f.count {
            let top = (f.start + f.dir * step * (i as f32 + 0.5)).with_y(f.top(i));
            self.stone.add_box(
                top - Y * 0.24,
                f.dir.abs() * (step - 0.004) + side.abs() * (HALF * 2.) + Y * 0.48,
                tint,
            )?;
            if f.count > 1 {
                let nose = top - f.dir * rise.signum() * (step * 0.5 - 0.017);
                self.metal.add_box(
                    nose - Y * 0.018,
                    side.abs() * 5.28 + f.dir.abs() * 0.045 + Y * 0.062,
                    gold(),
                )?;
            }
        }
        for sign in [-1., 1.] {
            let offset = side * sign * HALF;
            let a = f.start + offset;
            let b = f.end + offset;
            self.baluster(b)?;
            for end in [a, b] {
                jewel(&mut self.metal, end + Y * 1.35, 0.154, gold())?;
            }
            let n = (f.run / 3.2).ceil() as usize;
            for k in 0..n {
                let l = a.lerp(b, k as f32 / n as f32);
                let r = a.lerp(b, (k + 1) as f32 / n as f32);
                self.solid(
                    (l + r) * 0.5 + Y * 0.72,
                    (r - l).abs() + side.abs() * 0.15 + Y * 1.52,
                );
                self.pane(
                    [l, r, r + Y * 1.25, l + Y * 1.25],
                    Color { a: 0.115, ..tint },
                )?;
                self.baluster(l)?;
                line(&mut self.stone, l - Y * 0.35, l + Y * 1.3, 0.076, milk())?;
            }
            line(&mut self.stone, a - Y * 0.26, b - Y * 0.26, 0.29, deep())?;
            line(&mut self.metal, a + Y * 0.20, b + Y * 0.20, 0.048, gold())?;
            for f in [0.83, 0.875] {
                line(
                    &mut self.metal,
                    a - offset * (1. - f) - Y * 0.057,
                    b - offset * (1. - f) - Y * 0.057,
                    0.03,
                    gold(),
                )?;
            }
            for y in [1.08, 1.3] {
                line(&mut self.metal, a + Y * y, b + Y * y, 0.073, gold())?;
            }
            if f.start.y >= 72.
                || (rise == 0.
                    && f.run > 19.
                    && f.start.y >= 0.
                    && f.start.y < 38.
                    && f.start.z > -40.)
            {
                self.arcade(a, b, offset)?;
            }
            if rise != 0. {
                let p = mid + offset + Y * 1.28;
                if f.start.y.min(f.end.y) >= 36. {
                    for i in 0..13 {
                        let ray = |t: f32, d| {
                            p + Y * 0.73
                                + (Y * (TAU * t / 13.).cos() + f.dir * (TAU * t / 13.).sin()) * d
                        };
                        line(
                            &mut self.glow,
                            ray(i as f32, 0.37),
                            ray(i as f32, 0.63),
                            0.031,
                            light(),
                        )?;
                    }
                    jewel(&mut self.metal, p + Y * 0.73, 0.3, gold())?;
                } else {
                    line(&mut self.metal, p, p + Y * 0.98, 0.066, gold())?;
                    jewel(&mut self.glow, p + Y, 0.22, light())?;
                    jewel(&mut self.glow, p + Y * 1.2, 0.2, light())?;
                }
            }
        }
        Ok(())
    }

    fn furnish(&mut self, h: &Palace) -> EngineResult<()> {
        let at = |key: &str| h.decks[key].center;
        for (p, key, _, _) in h.fixtures() {
            line(&mut self.metal, p, p + Y * 0.94, 0.16, gold())?;
            self.stone
                .add_box(p + Y * 0.97, vec(1.34, 0.12, 0.78), deep())?;
            if key == "thirteenth_hour/bowl" {
                line(&mut self.glow, p + Y * 1.04, p + Y * 1.23, 0.35, milk())?;
            } else {
                self.glow
                    .add_box(p + Y * 1.05, vec(0.83, 0.038, 0.54), light())?;
                for i in 0..4 {
                    self.metal.add_box(
                        p + Y * 1.074 + Z * (i as f32 * 0.08 - 0.12),
                        vec(0.61, 0.015, 0.022),
                        deep(),
                    )?;
                }
            }
        }
        for i in 0..13 {
            let a = TAU * i as f32 / 13.;
            let ray = vec(a.sin(), 0., a.cos());
            let p = at("drum") + ray * 16.;
            line(&mut self.metal, p, p + Y * 6., 0.12, gold())?;
            jewel(&mut self.glow, p + Y * (1.9 + 1.4 * a.sin()), 0.58, light())?;
            let pot = at("garden") + ray * 12.;
            line(&mut self.stone, pot, pot + Y, 0.62, deep())?;
            for j in 0..5 {
                let b = TAU * j as f32 / 5.;
                let end = pot + vec(b.sin() * 0.7, 2.5 + b.cos(), b.cos() * 0.7);
                line(&mut self.stone, pot + Y, end, 0.07, rgb(62, 157, 122))?;
                jewel(
                    &mut self.stone,
                    end,
                    0.4,
                    if i % 3 == 0 {
                        milk()
                    } else {
                        rgb(147, 131, 204)
                    },
                )?;
            }
        }
        for (p, s) in [
            (at("garden") + vec(-7., 0., 6.), 1.),
            (at("hedge") + X * 3., 0.08),
        ] {
            line(&mut self.metal, p, p + Y * 5. * s, 0.19 * s, gold())?;
            line(
                &mut self.metal,
                p + (Y * 5. - X) * s,
                p + (Y * 5. + X) * s,
                0.14 * s,
                gold(),
            )?;
            for i in [-1., -0.34, 0.34, 1.] {
                line(
                    &mut self.metal,
                    p + (Y * 5. + X * i) * s,
                    p + (Y * 7. + X * i) * s,
                    0.09 * s,
                    gold(),
                )?;
            }
        }
        self.shelves(h)
    }

    fn shelves(&mut self, h: &Palace) -> EngineResult<()> {
        for key in [
            "library",
            "kitchen",
            "pantry",
            "suite",
            "linen",
            "laboratory",
        ] {
            let d = &h.decks[key];
            for sign in [-1., 1.] {
                let base = d.center + vec(sign * 6.8, 0., -d.half.z + 1.2);
                self.solid(base + Y * 2.2, vec(5.8, 4.4, 0.9));
                for j in 0..6 {
                    let p = base + Y * (j as f32 * 0.73 + 0.12);
                    self.stone.add_box(p, vec(5.8, 0.1, 0.94), deep())?;
                    for i in 0..12 {
                        let c = [gold(), milk(), rgb(127, 99, 143), rgb(60, 125, 124)][(i + j) % 4];
                        let a = p + X * (i as f32 - 5.5) * 0.43;
                        if key == "library" || key == "linen" || key == "suite" {
                            self.stone.add_box(a + Y * 0.32, vec(0.39, 0.54, 0.59), c)?;
                        } else {
                            line(&mut self.stone, a + Y * 0.06, a + Y * 0.48, 0.17, c)?;
                            line(&mut self.metal, a + Y * 0.49, a + Y * 0.59, 0.095, gold())?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
