//! The way into the world from the title room: the loading view's own
//! passage (`crate::loading`) opens behind a mouth in the room's wall. The
//! room has only the mouth (the wall's face over its round arch, and a dark
//! space behind it); the passage itself is drawn by `loading::way_in` from
//! the room's camera, cut to the mouth's outline, every frame the room
//! shows. When a character enters the world the camera turns from where it
//! is (the orrery, or the scrying mirror's dais) to the mouth and flies in;
//! at `loading::Z_CUT` the loading screen takes the same flight over, with
//! the same lens, speed, paintings and order: one passage, no cut to see.

use super::{at_az, ease, face, Title, LAMP_GAIN, ROOM_R};
use crate::loading;
use engine::prelude::*;

/// The mouth's bearing in the room and its half width (degrees): its edges
/// fall on the shell's own segments (96 round, 3.75 deg each), right of
/// the dais's alcove and out of the title's shot. Its chord is the
/// passage's width (`loading::HALF_W`).
pub(super) const MOUTH_AZ: f32 = 52.5;
const MOUTH_HALF: f32 = 11.25;
/// The passage in the room: its floor is the room's, so the loading view's
/// eye stands `-loading::FLOOR` above it; the vault springs and crowns here.
const EYE_Y: f32 = -loading::FLOOR;
const SPRING: f32 = loading::SPRING + EYE_Y;
/// The crown of the mouth's arch (the shell has a ring at this height).
pub(super) const MOUTH_TOP: f32 = SPRING + loading::HALF_W;
/// The mouth's chord, a little inside the shell's radius: the passage's z 0
/// (`ROOM_R * cos(MOUTH_HALF)` from the middle).
const START: f32 = -0.192_147;
/// The camera's turn to the mouth, then its flight in (seconds).
const TURN_S: f32 = 1.7;
const FLY_S: f32 = 1.5;
/// Where the turn ends: before the mouth, on the passage's middle line, a
/// little above the loading view's eye (passage frame).
const BEFORE: Vec3 = Vec3::new(0.0, 0.2, -4.4);

/// Whether the shell keeps a face at bearing `a`, height `y`: not in the mouth.
pub(super) fn in_mouth(a: f32, y: f32) -> bool {
    let d = ((a - MOUTH_AZ + 540.0) % 360.0 - 180.0).abs();
    d < MOUTH_HALF && y < MOUTH_TOP
}

/// A point of the mouth (x across, y up from the floor, z out from the
/// shell's radius) in the room's own frame.
fn room(v: Vec3) -> Vec3 {
    Quat::from_rotation_y(MOUTH_AZ.to_radians()) * v + at_az(MOUTH_AZ, ROOM_R, 0.0)
}

/// A point of the loading view's passage (x right as one looks in, y up
/// from its eye, z in from the mouth) in the room's frame, and back.
fn from_passage(p: Vec3) -> Vec3 {
    room(Vec3::new(-p.x, p.y + EYE_Y, p.z + START))
}

fn to_passage(r: Vec3) -> Vec3 {
    let v = Quat::from_rotation_y(-MOUTH_AZ.to_radians()) * (r - at_az(MOUTH_AZ, ROOM_R, 0.0));
    Vec3::new(-v.x, v.y - EYE_Y, v.z - START)
}

/// A direction of the passage's frame in the room's.
fn dir_from_passage(d: Vec3) -> Vec3 {
    Quat::from_rotation_y(MOUTH_AZ.to_radians()) * Vec3::new(-d.x, d.y, d.z)
}

/// The arch over the mouth, left foot to right (the room's frame, mouth z).
fn arch() -> Vec<Vec3> {
    const N: usize = 16;
    let hw = loading::HALF_W;
    (0..=N)
        .map(|i| {
            let a = std::f32::consts::PI * (1.0 - i as f32 / N as f32);
            Vec3::new(a.cos() * hw, SPRING + a.sin() * hw, START)
        })
        .collect()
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
    /// Builds the mouth: the wall's face over its round arch (filling the
    /// shell's square cut), and a dark space behind it that only shows
    /// where the passage is not drawn (never, while the mouth is in view).
    pub(super) fn build_passage(
        &mut self,
        world: &mut World,
        stone: CustomMaterialId,
        _brass: CustomMaterialId,
    ) -> EngineResult<()> {
        let wall_c = rgb(112, 106, 100);
        let mut m = Mesh::new();
        let arch = arch();
        for side in [-1.0f32, 1.0] {
            let corner = Vec3::new(side * loading::HALF_W, MOUTH_TOP, START);
            let half: Vec<Vec3> = arch
                .iter()
                .copied()
                .filter(|p| p.x * side >= -1e-3)
                .collect();
            for w in half.windows(2) {
                let tri = [corner, w[0], w[1]];
                let mut ids = vec![];
                for q in tri {
                    let id = m.add_point(q)?;
                    m.set_point_color(id, wall_c)?;
                    m.set_point_normal(id, -Vec3::Z)?;
                    ids.push(id);
                }
                face(&mut m, &ids, &tri, -Vec3::Z)?;
            }
        }
        let mouth = self.spawn(world, m, room(Vec3::ZERO), MOUTH_AZ)?;
        world.set_custom_material(mouth, stone)?;
        // The dark behind: a box round the mouth's back, open to the room.
        let mut back = Mesh::new();
        let dark = rgb(12, 11, 26);
        let (hw, top, depth) = (loading::HALF_W + 0.4, MOUTH_TOP + 0.4, 3.0);
        let z0 = START + 0.02;
        for (p, n) in [
            // Back, sides, roof and floor, all facing the mouth.
            (
                [
                    Vec3::new(hw, 0.0, z0 + depth),
                    Vec3::new(-hw, 0.0, z0 + depth),
                    Vec3::new(-hw, top, z0 + depth),
                    Vec3::new(hw, top, z0 + depth),
                ],
                -Vec3::Z,
            ),
            (
                [
                    Vec3::new(-hw, 0.0, z0),
                    Vec3::new(-hw, 0.0, z0 + depth),
                    Vec3::new(-hw, top, z0 + depth),
                    Vec3::new(-hw, top, z0),
                ],
                Vec3::X,
            ),
            (
                [
                    Vec3::new(hw, 0.0, z0 + depth),
                    Vec3::new(hw, 0.0, z0),
                    Vec3::new(hw, top, z0),
                    Vec3::new(hw, top, z0 + depth),
                ],
                -Vec3::X,
            ),
            (
                [
                    Vec3::new(-hw, top, z0),
                    Vec3::new(-hw, top, z0 + depth),
                    Vec3::new(hw, top, z0 + depth),
                    Vec3::new(hw, top, z0),
                ],
                -Vec3::Y,
            ),
            (
                [
                    Vec3::new(hw, 0.0, z0),
                    Vec3::new(hw, 0.0, z0 + depth),
                    Vec3::new(-hw, 0.0, z0 + depth),
                    Vec3::new(-hw, 0.0, z0),
                ],
                Vec3::Y,
            ),
        ] {
            let mut ids = vec![];
            for q in p {
                let id = back.add_point(q)?;
                back.set_point_color(id, dark)?;
                back.set_point_normal(id, n)?;
                ids.push(id);
            }
            face(&mut back, &ids, &p, n)?;
        }
        self.spawn(world, back, room(Vec3::ZERO), MOUTH_AZ)?;
        // The passage's cool light, spilling out a little onto the floor
        // and the wall round the mouth.
        let lamp = world.add_lamp(Lamp::point(
            self.at(room(Vec3::new(0.0, 2.0, -0.7))),
            rgb(190, 190, 255),
            0.7 * LAMP_GAIN,
            7.0,
        ))?;
        self.lamps.push(lamp);
        Ok(())
    }

    /// The room's camera in the passage's frame (for `loading::way_in`).
    pub fn way_camera(&self, world: &World) -> loading::WayCam {
        let c = world.camera();
        let back = |p: Vec3| Quat::from_rotation_y(-self.room_turn().to_radians()) * p;
        loading::WayCam {
            eye: to_passage(back(c.eye())),
            target: to_passage(back(c.target())),
            fov_deg: c.fov_y_degrees(),
        }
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
    /// camera stands at `loading::Z_CUT` in the passage, where the loading
    /// screen takes the flight over.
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
        let before = from_passage(BEFORE);
        let ahead = dir_from_passage(Vec3::Z);
        let fov_in = loading::cut_fov_deg(frame.width as f32, frame.height as f32);
        let (eye, dir, fov) = if t < TURN_S {
            // Turn round to the mouth while stepping before it.
            let k = ease(t / TURN_S);
            let d0 = (d.look - d.eye).normalize_or_zero();
            let y0 = d0.x.atan2(d0.z);
            let mut y1 = ahead.x.atan2(ahead.z);
            while y1 - y0 > std::f32::consts::PI {
                y1 -= std::f32::consts::TAU;
            }
            while y1 - y0 < -std::f32::consts::PI {
                y1 += std::f32::consts::TAU;
            }
            let yaw = y0 + (y1 - y0) * k;
            let pitch = d0.y.asin() * (1.0 - k);
            let dir = Vec3::new(
                yaw.sin() * pitch.cos(),
                pitch.sin(),
                yaw.cos() * pitch.cos(),
            );
            let p = d.eye.lerp(before, k) + Vec3::Y * 0.25 * (std::f32::consts::PI * k).sin();
            (p, dir, d.fov + (fov_in - d.fov) * k)
        } else {
            // Then in, faster and faster, to the loading screen's own speed
            // at its own place (a Hermite curve: still at the start, ending
            // at loading::SPEED).
            let k = ((t - TURN_S) / FLY_S).clamp(0.0, 1.0);
            let span = loading::Z_CUT - BEFORE.z;
            let m1 = loading::SPEED * FLY_S / span;
            let s = (3.0 - 2.0 * k) * k * k + (k * k * k - k * k) * m1;
            let p = Vec3::new(0.0, BEFORE.y * (1.0 - s), BEFORE.z + span * s);
            (from_passage(p), ahead, fov_in)
        };
        let turn = self.room_turn();
        world.look_first_person(
            self.at(eye),
            dir.x.atan2(dir.z).to_degrees() + turn,
            dir.y.asin().to_degrees(),
        );
        // After the look: a first-person camera starts with the default lens,
        // and the flight must end with the loading screen's.
        world.set_camera_lens(fov, 0.05);
        let done = t >= TURN_S + FLY_S;
        if done && std::env::var_os("ENGINE_VERIFY").is_some() {
            eprintln!("solvane: the way in hands over at time {:.3}", frame.time);
        }
        Ok(done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mouth_is_the_passage() {
        // Its chord is the passage's width, on the shell's segments.
        let half = MOUTH_HALF.to_radians();
        assert!((ROOM_R * half.sin() - loading::HALF_W).abs() < 1e-3);
        assert!((ROOM_R * half.cos() - ROOM_R - START).abs() < 1e-4);
        assert!((MOUTH_HALF / 3.75).fract().abs() < 1e-6);
        // The frames meet: there and back.
        let p = Vec3::new(0.7, -0.3, 5.0);
        assert!((to_passage(from_passage(p)) - p).length() < 1e-4);
        assert!(
            (from_passage(Vec3::new(loading::HALF_W, 0.0, 0.0))
                - at_az(MOUTH_AZ - MOUTH_HALF, ROOM_R, EYE_Y))
            .length()
                < 1e-3
                || (from_passage(Vec3::new(loading::HALF_W, 0.0, 0.0))
                    - at_az(MOUTH_AZ + MOUTH_HALF, ROOM_R, EYE_Y))
                .length()
                    < 1e-3
        );
    }
}
