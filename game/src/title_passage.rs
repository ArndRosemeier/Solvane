//! The way into the world from the title room: a stone passage through the
//! room's wall, like the loading view's (`crate::loading`), ribbed by brass
//! and moon-glass arches, two paintings at its mouth and the pale light at
//! its end. When a character enters the world the camera turns from where
//! it is (the orrery, or the scrying mirror's dais) to the mouth and flies
//! in; the loading view takes over inside, so the flight goes on unbroken.

use super::{at_az, ease, face, lit, panel, Title, GLOW_GAIN, LAMP_GAIN, MOONGLASS_WGSL};
use super::{CRACKS_WGSL, ROOM_R, SILL_Y};
use engine::prelude::*;

/// The mouth's bearing in the room and its half width (degrees): its edges
/// fall on the shell's own segments (96 round, 3.75 deg each), right of
/// the dais's alcove and out of the title's shot.
pub(super) const MOUTH_AZ: f32 = 52.5;
const MOUTH_HALF: f32 = 7.5;
/// The passage: half its width (the mouth's chord), where the vault
/// springs, its length.
const HALF_W: f32 = 1.305;
const SPRING: f32 = SILL_Y - HALF_W;
const LENGTH: f32 = 16.0;
/// Where the passage starts (the mouth's chord, a little inside the shell's
/// radius) and where its floor starts (past the room's own floor disc).
const START: f32 = -0.09;
const FLOOR_FROM: f32 = 0.32;
/// The camera's turn to the mouth, then its flight in (seconds).
const TURN_S: f32 = 1.7;
const FLY_S: f32 = 1.3;

/// Whether the shell keeps a face at bearing `a`, height `y`: not in the mouth.
pub(super) fn in_mouth(a: f32, y: f32) -> bool {
    let d = ((a - MOUTH_AZ + 540.0) % 360.0 - 180.0).abs();
    d < MOUTH_HALF && y < SILL_Y
}

/// A point of the passage (x across, y up, z out from the mouth) in the
/// room's own frame.
fn room(v: Vec3) -> Vec3 {
    Quat::from_rotation_y(MOUTH_AZ.to_radians()) * v + at_az(MOUTH_AZ, ROOM_R, 0.0)
}

/// The cross-section round the passage, left floor corner over the vault
/// to the right one, with the way in (unit, toward the middle).
fn section() -> Vec<(Vec2, Vec2)> {
    let mut pts = vec![
        (Vec2::new(-HALF_W, 0.0), Vec2::X),
        (Vec2::new(-HALF_W, SPRING), Vec2::X),
    ];
    const VAULT: usize = 12;
    for i in 1..VAULT {
        let a = std::f32::consts::PI * (1.0 - i as f32 / VAULT as f32);
        let d = Vec2::new(a.cos(), a.sin());
        pts.push((Vec2::new(0.0, SPRING) + d * HALF_W, -d));
    }
    pts.push((Vec2::new(HALF_W, SPRING), -Vec2::X));
    pts.push((Vec2::new(HALF_W, 0.0), -Vec2::X));
    pts
}

fn quad(m: &mut Mesh, p: [Vec3; 4], facing: Vec3, color: Color) -> EngineResult<()> {
    let n = facing.normalize_or_zero();
    let mut ids = vec![];
    for q in p {
        let id = m.add_point(q)?;
        m.set_point_color(id, color)?;
        m.set_point_normal(id, n)?;
        ids.push(id);
    }
    face(m, &ids, &p, facing)
}

/// The camera's way in: from where it was (room frame) since when.
#[derive(Clone, Copy, Debug)]
pub(super) struct Dive {
    eye: Vec3,
    look: Vec3,
    fov: f32,
    since: f32,
}

impl Title {
    /// Builds the passage behind the mouth (the shell leaves the mouth open).
    pub(super) fn build_passage(
        &mut self,
        world: &mut World,
        stone: CustomMaterialId,
        brass: CustomMaterialId,
    ) -> EngineResult<()> {
        let sec = section();
        let wall_c = rgb(112, 106, 100);
        let p3 = |p: Vec2, z: f32| Vec3::new(p.x, p.y, z);
        // Walls and vault, in metre-long rings, and the floor.
        let mut tube = Mesh::new();
        let steps = (LENGTH - START).ceil() as usize;
        for k in 0..steps {
            let z0 = START + k as f32;
            let z1 = (z0 + 1.0).min(LENGTH);
            for w in sec.windows(2) {
                let ((a, na), (b, nb)) = (w[0], w[1]);
                let n = (na + nb).normalize_or_zero();
                quad(
                    &mut tube,
                    [p3(a, z0), p3(b, z0), p3(b, z1), p3(a, z1)],
                    Vec3::new(n.x, n.y, 0.0),
                    wall_c,
                )?;
            }
            let f0 = z0.max(FLOOR_FROM);
            if z1 > f0 {
                quad(
                    &mut tube,
                    [
                        Vec3::new(-HALF_W, 0.0, f0),
                        Vec3::new(HALF_W, 0.0, f0),
                        Vec3::new(HALF_W, 0.0, z1),
                        Vec3::new(-HALF_W, 0.0, z1),
                    ],
                    Vec3::Y,
                    rgb(70, 68, 72),
                )?;
            }
        }
        // The wall's face over the round arch, filling the mouth's square top.
        for side in [-1.0f32, 1.0] {
            let corner = Vec3::new(side * HALF_W, SILL_Y, START);
            let mut ids = vec![];
            let mut pts = vec![];
            let arch: Vec<Vec2> = sec
                .iter()
                .map(|s| s.0)
                .filter(|p| p.y >= SPRING - 1e-3 && p.x * side >= -1e-3)
                .collect();
            for w in arch.windows(2) {
                let (a, b) = (p3(w[0], START), p3(w[1], START));
                ids.clear();
                pts.clear();
                for q in [corner, a, b] {
                    let id = tube.add_point(q)?;
                    tube.set_point_color(id, wall_c)?;
                    tube.set_point_normal(id, -Vec3::Z)?;
                    ids.push(id);
                    pts.push(q);
                }
                face(&mut tube, &ids, &pts, -Vec3::Z)?;
            }
        }
        let tube = self.spawn(world, tube, room(Vec3::ZERO), MOUTH_AZ)?;
        world.set_custom_material(tube, stone)?;

        // The arches: brass and moon-glass in turn, a band round the vault
        // and down the walls (not across the floor).
        let glass = world.add_material(
            CustomMaterial::new(
                "title_way_glass",
                lit(&format!("{CRACKS_WGSL}{MOONGLASS_WGSL}")),
            )
            .param(0, [0.55, 0.7, 0.0, 0.0]),
        )?;
        for k in 0..6 {
            let z = 1.0 + 2.6 * k as f32;
            let (inset, depth) = (0.12, 0.2);
            let mut band = Mesh::new();
            let c = if k % 2 == 0 {
                rgb(180, 130, 70)
            } else {
                rgb(200, 210, 235)
            };
            for w in sec.windows(2) {
                let ((a, na), (b, nb)) = (w[0], w[1]);
                let (ai, bi) = (a + na * inset, b + nb * inset);
                quad(
                    &mut band,
                    [p3(a, z), p3(b, z), p3(bi, z), p3(ai, z)],
                    -Vec3::Z,
                    c,
                )?;
                let n = (na + nb).normalize_or_zero();
                quad(
                    &mut band,
                    [p3(ai, z), p3(bi, z), p3(bi, z + depth), p3(ai, z + depth)],
                    Vec3::new(n.x, n.y, 0.0),
                    c,
                )?;
            }
            let band = self.spawn(world, band, room(Vec3::ZERO), MOUTH_AZ)?;
            world.set_custom_material(band, if k % 2 == 0 { brass } else { glass })?;
        }

        // Two paintings by the mouth, one on each wall, facing across.
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let pic = &self.pictures.way[i];
            let h = 1.45;
            let w = (h * pic.w as f32 / pic.h.max(1) as f32).min(2.1);
            let mut m = panel(w, h, pic, 0.0)?;
            m.set_surface_material(SurfaceMaterial {
                roughness: 0.6,
                metallic: 0.0,
                emission: 0.35,
                ..SurfaceMaterial::default()
            });
            let at = room(Vec3::new(side * (HALF_W - 0.03), 1.25, 2.3));
            // A panel faces +Z; turned to face the passage's middle.
            let yaw = MOUTH_AZ + if side < 0.0 { 90.0 } else { -90.0 };
            self.spawn(world, m, at, yaw)?;
            // A thin brass frame round it.
            let mut frame = Mesh::new();
            let (hw, hh, t) = (w * 0.5, h * 0.5, 0.06);
            for (c, sz) in [
                (
                    Vec3::new(0.0, hh + t * 0.5, 0.0),
                    Vec3::new(w + 2.0 * t, t, 0.05),
                ),
                (
                    Vec3::new(0.0, -hh - t * 0.5, 0.0),
                    Vec3::new(w + 2.0 * t, t, 0.05),
                ),
                (Vec3::new(-hw - t * 0.5, 0.0, 0.0), Vec3::new(t, h, 0.05)),
                (Vec3::new(hw + t * 0.5, 0.0, 0.0), Vec3::new(t, h, 0.05)),
            ] {
                frame.add_box(c, sz, rgb(190, 140, 70))?;
            }
            let f = self.spawn(world, frame, at, yaw)?;
            world.set_custom_material(f, brass)?;
        }

        // The light at the end, and the cool light it throws down the passage.
        let mut end = Mesh::new();
        let ring: Vec<Vec3> = sec.iter().map(|s| p3(s.0, LENGTH - 0.01)).collect();
        let mid = Vec3::new(0.0, SPRING * 0.7, LENGTH - 0.01);
        for w in ring
            .windows(2)
            .chain(std::iter::once(&[ring[ring.len() - 1], ring[0]][..]))
        {
            let tri = [mid, w[0], w[1]];
            let mut ids = vec![];
            for q in tri {
                let id = end.add_point(q)?;
                end.set_point_color(id, Color::WHITE)?;
                end.set_point_normal(id, -Vec3::Z)?;
                ids.push(id);
            }
            face(&mut end, &ids, &tri, -Vec3::Z)?;
        }
        end.set_surface_material(SurfaceMaterial {
            roughness: 1.0,
            metallic: 0.0,
            emission: 4.0 * GLOW_GAIN,
            ..SurfaceMaterial::default()
        });
        self.spawn(world, end, room(Vec3::ZERO), MOUTH_AZ)?;
        let lamp = world.add_lamp(Lamp::point(
            self.at(room(Vec3::new(0.0, 2.2, LENGTH - 3.0))),
            rgb(200, 205, 255),
            2.2 * LAMP_GAIN,
            16.0,
        ))?;
        self.lamps.push(lamp);
        Ok(())
    }

    /// Into the world: the camera starts its turn to the passage (once).
    pub fn dive(&mut self, world: &World, now: f32) {
        if self.dive.is_some() {
            return;
        }
        let c = world.camera();
        let back = |p: Vec3| Quat::from_rotation_y(-self.room_turn().to_radians()) * p;
        self.dive = Some(Dive {
            eye: back(c.eye()),
            look: back(c.target()),
            fov: c.fov_y_degrees(),
            since: now,
        });
    }

    /// One frame of the way in (the room lives on round it). True once the
    /// camera is inside the passage, where the loading view takes over.
    pub fn dive_frame(
        &mut self,
        world: &mut World,
        frame: &Frame,
        light: &crate::look::LightFile,
    ) -> EngineResult<bool> {
        self.ambient(world, frame, light)?;
        let Some(d) = self.dive else {
            return Ok(true);
        };
        let t = frame.time - d.since;
        let before = room(Vec3::new(0.0, 1.75, -4.4));
        let deep = room(Vec3::new(0.0, 1.65, LENGTH));
        let inside = room(Vec3::new(0.0, 1.7, 7.5));
        let fov_in = 58.0;
        let (eye, dir, fov) = if t < TURN_S {
            // Turn round to the mouth while stepping before it.
            let k = ease(t / TURN_S);
            let d0 = (d.look - d.eye).normalize_or_zero();
            let d1 = (deep - before).normalize_or_zero();
            let y0 = d0.x.atan2(d0.z);
            let mut y1 = d1.x.atan2(d1.z);
            while y1 - y0 > std::f32::consts::PI {
                y1 -= std::f32::consts::TAU;
            }
            while y1 - y0 < -std::f32::consts::PI {
                y1 += std::f32::consts::TAU;
            }
            let yaw = y0 + (y1 - y0) * k;
            let pitch = d0.y.asin() + (d1.y.asin() - d0.y.asin()) * k;
            let dir = Vec3::new(
                yaw.sin() * pitch.cos(),
                pitch.sin(),
                yaw.cos() * pitch.cos(),
            );
            let p = d.eye.lerp(before, k) + Vec3::Y * 0.25 * (std::f32::consts::PI * k).sin();
            (p, dir, d.fov + (fov_in - d.fov) * k)
        } else {
            // Then in, faster and faster.
            let k = ((t - TURN_S) / FLY_S).clamp(0.0, 1.0);
            (
                before.lerp(inside, k * k),
                (deep - before).normalize_or_zero(),
                fov_in,
            )
        };
        world.set_camera_lens(fov, 0.05);
        let turn = self.room_turn();
        world.look_first_person(
            self.at(eye),
            dir.x.atan2(dir.z).to_degrees() + turn,
            dir.y.asin().to_degrees(),
        );
        Ok(t >= TURN_S + FLY_S)
    }
}
