//! Violet drops lead away from the spoons. In the salt cellar, an old
//! strike ends at the snapped staves. The actual lunge paints its own line.
//! All of this is drawn only. Neither mesh adds a collider or a raised floor.

use super::{bad, glow, place, PieceKind, Warren, Y, Z};
use crate::dungeon::add_turned_box;
use crate::towns::landmarks::beam;
use engine::prelude::*;
use std::f32::consts::TAU;

pub const SALT: [f32; 3] = [-1555., -22., 3569.];
pub const SALT_RADIUS: f32 = 1.8;
const ORIGIN: Vec3 = Vec3::new(SALT[0], SALT[1], SALT[2]);
const X: Vec3 = Vec3::X;
const CASK: Vec3 = Vec3::new(-1551., -22., 3558.5);
const BEND: Vec3 = Vec3::new(-1538.7, -19.35, 3558.);
const CAGES: [(Vec3, Vec3); 3] = [
    (BEND, X),
    (Vec3::new(-1557., -19.4, 3556.35), Vec3::NEG_Z),
    (Vec3::new(-1557., -19.4, 3571.65), Z),
];

pub(crate) fn lamps() -> [Lamp; 3] {
    CAGES.map(|(at, _)| {
        if at == BEND {
            Lamp::point(at, rgb(255, 172, 69), 11., 6.).shadows(false)
        } else {
            Lamp::point(at, rgb(255, 202, 137), 22., 13.).shadows(false)
        }
    })
}

pub(super) struct Plan([PreparedMesh; 2]);
pub(super) struct Scene([EntityId; 2]);

impl Plan {
    pub(super) fn prepare(w: &Warren) -> EngineResult<Self> {
        let mut wood = Mesh::new();
        let mut bright = Mesh::new();
        trail(w, &mut wood, &mut bright)?;
        broken_cask(w, &mut wood)?;
        salt(w, &mut wood)?;
        for (at, wall) in CAGES {
            cage(&mut wood, &mut bright, at, wall)?;
        }
        bright.set_surface_material(glow(0.9));
        Ok(Self([wood.prepare(), bright.prepare()]))
    }

    pub(super) fn spawn(
        self,
        world: &mut World,
        entities: &mut Vec<EntityId>,
    ) -> EngineResult<Scene> {
        let [wood, bright] = self.0;
        let ids = [
            world.place_prepared(wood, place(ORIGIN))?,
            world.place_prepared(bright, place(ORIGIN))?,
        ];
        for id in ids {
            world.set_casts_shadow(id, false)?;
            world.set_unseen(id, true)?;
            entities.push(id);
        }
        Ok(Scene(ids))
    }
}

impl Scene {
    pub(super) fn sync(&self, world: &mut World) -> EngineResult<()> {
        let eye = world.camera().eye();
        let hidden = eye.y > 0. || eye.distance_squared(ORIGIN) > 120. * 120.;
        if world.is_unseen(self.0[0]) != hidden {
            for id in self.0 {
                world.set_unseen(id, hidden)?;
            }
        }
        Ok(())
    }
}

// Work in metres from the spill. Even a small droplet follows the carved
// floor, including the two-metre descent between the bends.
fn floor(w: &Warren, p: Vec3) -> EngineResult<Vec3> {
    let y = w
        .dry_floor_below((p + Y * 1.5).to_array(), 3.)
        .ok_or_else(|| bad(format!("No dry footing in the salt cellar at {p:?}")))?;
    Ok(Vec3::new(p.x, y, p.z) - ORIGIN)
}

fn cylinder(m: &mut Mesh, p: Vec3, axis: Vec3, r: f32, length: f32, c: Color) -> EngineResult<()> {
    m.append_translated(&Mesh::cylinder(p, axis, r, length, 9, c)?, Vec3::ZERO)
}

fn trail(w: &Warren, wood: &mut Mesh, glass: &mut Mesh) -> EngineResult<()> {
    let Some(PieceKind::Tunnel { points, .. }) = w
        .file()
        .pieces
        .iter()
        .find(|p| p.id == "salt_run")
        .map(|p| &p.kind)
    else {
        return Err(bad("The alchemist needs the salt run"));
    };
    let violet = rgb(157, 50, 223);
    let direction = (Z - X).normalize();
    let flask = floor(w, Vec3::new(-1526., -20., 3543.))? + Y * 0.216;
    glass.append_translated(&Mesh::ball(flask, 0.22, rgb(115, 34, 178))?, Vec3::ZERO)?;
    let neck = (direction - Y * 0.38).normalize();
    cylinder(glass, flask + neck * 0.29, neck, 0.082, 0.23, violet)?;
    cylinder(
        wood,
        flask + neck * 0.40,
        neck,
        0.108,
        0.048,
        rgb(216, 144, 50),
    )?;
    cylinder(
        glass,
        floor(w, flask + ORIGIN + direction * 0.5)?,
        Y,
        0.248,
        0.067,
        violet,
    )?;
    for segment in points.windows(2).take_while(|s| s[0][2] < BEND.z) {
        let [a, b] = [segment[0], segment[1]].map(Vec3::from_array);
        let steps = (a.distance(b) / 0.65).ceil() as usize;
        for i in 0..steps {
            let p = a.lerp(b, i as f32 / steps as f32);
            if p.z > BEND.z || (p - (flask + ORIGIN)).dot(direction) < 0.75 {
                continue;
            }
            let (s, c) = (i as f32 * 2.3).sin_cos();
            let at = floor(w, p + X * s * 0.16)? + Y * 0.012;
            cylinder(glass, at, Y, 0.086 + 0.038 * c, 0.057, violet)?;
            cylinder(glass, at + Y * 0.036, Y, 0.025, 0.018, rgb(242, 165, 255))?;
        }
    }
    Ok(())
}

fn cage(wood: &mut Mesh, glass: &mut Mesh, at: Vec3, wall: Vec3) -> EngineResult<()> {
    let p = at - ORIGIN;
    let brass = rgb(158, 95, 31);
    let iron = rgb(65, 53, 49);
    let bar = p + Y * 0.49;
    beam(
        wood,
        bar - wall * 0.17,
        bar + wall * 3.2,
        0.14,
        rgb(117, 69, 37),
    )?;
    beam(wood, bar, p, 0.045, iron)?;
    cylinder(glass, p, Y, 0.198, 0.39, rgb(255, 185, 71))?;
    for y in [-0.206, 0.206] {
        cylinder(wood, p + Y * y, Y, 0.257, 0.06, brass)?;
    }
    for i in 0..6 {
        let (s, c) = (i as f32 * TAU / 6.).sin_cos();
        let q = p + (X * s + Z * c) * 0.204;
        beam(wood, q - Y * 0.2, q + Y * 0.2, 0.031, iron)?;
    }
    if at == BEND {
        // Short strips of drying cloth above head height, facing the turn.
        beam(wood, bar, bar - X * 1.95, 0.065, brass)?;
        for i in 0..4 {
            let h = [0.47, 0.65, 0.50, 0.56][i];
            let colour = if i % 2 == 0 {
                rgb(212, 78, 20)
            } else {
                rgb(255, 183, 41)
            };
            let top = bar - X * (0.53 + 0.37 * i as f32);
            wood.add_box(top - Y * (h * 0.5), [0.31, h, 0.028], colour)?;
            for dx in [-0.09, 0., 0.09] {
                wood.add_box(top - Y * h + X * dx, [0.07, 0.1 + dx * 0.6, 0.02], colour)?;
            }
        }
    }
    Ok(())
}

fn salt(w: &Warren, m: &mut Mesh) -> EngineResult<()> {
    // A long split in a fallen sack, with a folded lip above the spill.
    let sack = floor(w, ORIGIN + Z * 1.99)? + Y * 0.235;
    cylinder(m, sack, Z, 0.35, 0.88, rgb(174, 135, 85))?;
    cylinder(m, sack - Z * 0.43, Z, 0.38, 0.079, rgb(225, 194, 146))?;
    cylinder(m, sack - Z * 0.476, Z, 0.31, 0.02, rgb(85, 62, 42))?;
    for dx in [-0.23, -0.07, 0.09, 0.20] {
        let end = sack - Z * 0.48 + X * dx + Y * 0.26;
        beam(
            m,
            end,
            end - Z * 0.13 - Y * (0.13 + dx * 0.35),
            0.032,
            rgb(235, 201, 140),
        )?;
    }
    // A low irregular edge at the contact radius. Sample the floor beneath
    // each grain so even the far side reads clearly on an uneven carve.
    for i in 0..180 {
        let t = (i as f32 + 0.5) / 180.;
        let (s, c) = (i as f32 * 2.4).sin_cos();
        let delta = (X * s + Z * c) * SALT_RADIUS * t.sqrt();
        let at = floor(w, ORIGIN + delta)?;
        let r = 0.085 + 0.067 * (1. - t) + 0.025 * s;
        let size = Vec3::new(r, r * 0.8, r * 1.06);
        let u = (X * s + Z * c + Y * (0.56 * c)).normalize();
        let v = (Y - u * u.y).normalize();
        let white = [rgb(249, 246, 228), rgb(207, 220, 232), rgb(251, 247, 252)][i % 3];
        add_turned_box(m, at + Y * 0.028, [u, v, u.cross(v)], size, white)?;
    }
    Ok(())
}

fn broken_cask(w: &Warren, m: &mut Mesh) -> EngineResult<()> {
    let cask = floor(w, CASK)?;
    let forward = (X - Z).normalize();
    let across = forward.cross(Y);
    // Faded remains of an earlier strike. The bright moving warning is
    // reserved for a real attack and never appears in this mesh.
    for i in 0..19 {
        let q = CASK - forward * (0.34 + i as f32 * 0.31);
        let at = floor(w, q)? + Y * 0.012;
        let width = if i % 4 == 1 { 0.13 } else { 0.20 };
        add_turned_box(
            m,
            at,
            [across, Y, -forward],
            Vec3::new(width, 0.023, 0.16),
            rgb(124, 142, 49),
        )?;
        cylinder(
            m,
            at + across * width + Y * 0.022,
            Y,
            0.046,
            0.03,
            rgb(178, 191, 86),
        )?;
    }
    let oak = rgb(143, 79, 40);
    let heart = rgb(237, 172, 92);
    let iron = rgb(73, 78, 82);
    cylinder(m, cask, Y, 0.481, 0.18, oak)?;
    cylinder(m, cask + Y * 0.153, Y, 0.50, 0.102, iron)?;
    // The impact has sheared off the near side. Two crooked uprights
    // carry the torn upper hoop away from the straight line in the floor.
    let mut last = None;
    for i in 0..9 {
        let (s, c) = ((i as f32 - 4.) * 0.448).sin_cos();
        let radial = forward * c + across * s;
        let a = cask + radial * 0.41;
        let h = [0.41, 0.70, 0.86, 1.14, 0.92, 1.22, 0.98, 0.65, 0.33][i];
        let b = a + radial * 0.17 + Y * h;
        beam(m, a, b, 0.177, oak)?;
        beam(m, b, b + Y * 0.092 - across * 0.065, 0.058, heart)?;
        let joint = a + radial * 0.255 + Y * (h * 0.33 + 0.26);
        if let Some(prev) = last {
            beam(m, prev, joint, 0.079, iron)?;
        }
        last = Some(joint);
    }
    for sign in [-1., 1.] {
        let edge = cask + across * (0.32 * sign);
        beam(
            m,
            edge + Y * 0.22,
            edge + across * sign * 0.82 + forward * 0.62,
            0.125,
            oak,
        )?;
        beam(m, edge + Y * 0.16, edge - forward * 1.03, 0.082, heart)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spill_and_broken_cask_keep_the_charge_lane_clear() {
        let dir = solvane_base::repo::data().join("dungeons");
        let w = Warren::load(&dir, "underways").unwrap();
        let mut spill = Mesh::new();
        salt(&w, &mut spill).unwrap();
        let (lo, hi) = spill.bounds().unwrap();
        assert!(lo.x < -1.7 && hi.x > 1.7 && lo.z < -1.7 && hi.z > 1.7);
        let lane = 3564.;
        assert!(lo.z + ORIGIN.z > lane + 2.);
        let mut barrel = Mesh::new();
        broken_cask(&w, &mut barrel).unwrap();
        assert!(barrel.bounds().unwrap().1.z + ORIGIN.z < lane - 1.);
        for (at, _) in CAGES {
            assert!(w.open(at.to_array()) > 0.2, "lamp buried at {at:?}");
            let delta = at - Vec3::new(-1557., at.y, lane);
            assert!(delta.length() > 7.25);
        }
    }

    #[test]
    #[ignore = "slow: prepare the salt cellar meshes against the carved floor"]
    fn the_flask_and_both_chamber_lamps_are_prepared_off_thread() {
        let dir = solvane_base::repo::data().join("dungeons");
        let w = Warren::load(&dir, "underways").unwrap();
        let plan = Plan::prepare(&w).unwrap();
        assert!(plan.0.iter().all(|mesh| mesh.triangle_count() > 0));
    }
}
