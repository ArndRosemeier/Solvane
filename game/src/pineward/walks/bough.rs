//! An eight-sided bracket around each tree. Facing the door, one corner
//! runs further out to carry the stair or bridge across the full opening.
use super::*;
use crate::land::quad;

const SHOULDER: f32 = RADIUS - 1.65;

struct Deck {
    centre: Vec3,
    inward: Vec3,
    front: Vec3,
    approach: f32,
}

impl Deck {
    fn new(centre: Vec3) -> Self {
        let line = if centre.z > 0. { ASCENT } else { SKY };
        Self {
            centre,
            inward: Vec3::X * -centre.x.signum(),
            front: Vec3::Z * -centre.z.signum(),
            approach: (centre.z - line).abs(),
        }
    }

    fn at(&self, x: f32, z: f32) -> Vec3 {
        self.centre + self.inward * x + self.front * z
    }

    /// Distance from a cardinal point to the first cut on the rim.
    fn shoulder(&self, x: f32, z: f32) -> f32 {
        if x > 0. && z > 0. {
            self.approach + WIDTH * 0.5
        } else {
            SHOULDER
        }
    }

    fn edge(&self, side: f32, z: f32) -> f32 {
        RADIUS - (z.abs() - self.shoulder(side, z)).max(0.)
    }

    /// Two broad timbers cross under the main square. A turned square at
    /// each elbow fills precisely the triangular half under the clipped rim.
    fn floor(&self, boxes: &mut Boxes) {
        let mut slab = |p: Vec3, x: f32, z: f32, yaw: f32| {
            let at = Place::new(p.x, p.y - 0.1, p.z).with_yaw_deg(yaw);
            boxes.push((at, Vec3::new(x, 0.1, z)));
        };
        slab(self.centre, RADIUS, SHOULDER, 0.);
        slab(self.centre, SHOULDER, RADIUS, 0.);
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                let s = self.shoulder(x, z);
                let half = (RADIUS - s) * std::f32::consts::FRAC_1_SQRT_2;
                slab(self.at(s * x, s * z), half, half, 45.);
                if s > SHOULDER {
                    // Carry both straight sides out to the longer shoulder.
                    let a = (RADIUS - SHOULDER) * 0.5;
                    let b = (s - SHOULDER) * 0.5;
                    slab(self.at(SHOULDER + a, SHOULDER + b), a, b, 0.);
                    slab(self.at(SHOULDER + b, SHOULDER + a), b, a, 0.);
                }
            }
        }
    }

    fn boards(&self, m: &mut Mesh) -> EngineResult<()> {
        let rows = 30;
        let spacing = 2. * RADIUS / rows as f32;
        // Joints skip between three joists. Splits and nails run with the
        // grain, and windblown needles collect behind the perimeter posts.
        for i in 0..rows {
            let z = -RADIUS + (i as f32 + 0.5) * spacing;
            let joint = ((i * 7 % 3) as f32 - 1.) * 0.85;
            for side in [-1., 1.] {
                let edge = self.edge(side, z);
                let end = side * (edge + (i * 7 % 5) as f32 * 0.013);
                let top = self.at((joint + end) * 0.5, z);
                let seed = i + usize::from(side > 0.) * rows;
                plank(
                    m,
                    top,
                    (end - joint).abs() - 0.01,
                    spacing - 0.012,
                    seed,
                    false,
                )?;
                if seed % 7 == 2 {
                    litter(m, self.at(side * (edge - 0.26), z), seed)?;
                }
            }
        }
        for x in [-0.85, 0., 0.85] {
            let below = Vec3::Y * 0.2;
            beam(
                m,
                self.at(x, -RADIUS) - below,
                self.at(x, RADIUS) - below,
                0.24,
                rgb(86, 62, 42),
            )?;
        }
        Ok(())
    }

    fn rim(&self, m: &mut Mesh, boxes: &mut Boxes) -> EngineResult<()> {
        let long = self.shoulder(1., 1.);
        let short = SHOULDER;
        let d = RADIUS;
        let corners = [
            self.at(d, long),
            self.at(long, d),
            self.at(-short, d),
            self.at(-d, short),
            self.at(-d, -short),
            self.at(-short, -d),
            self.at(short, -d),
            self.at(d, -short),
        ];
        for i in 0..8 {
            let a = corners[i];
            let b = corners[(i + 1) % 8];
            let out = (a - self.centre).normalize();
            let timber = rgb(87, 60, 41);
            let sill = Vec3::Y * 0.22;
            beam(m, a - sill, b - sill, 0.29, timber)?;
            // Spokes with projecting end grain, knees tucked into each fork.
            let tip = a - Vec3::Y * 0.42 + out * 0.12;
            let root = self.centre - Vec3::Y * 0.42;
            beam(m, root, tip, 0.23, timber)?;
            beam(m, tip, tip + out * 0.045, 0.22, rgb(145, 105, 66))?;
            beam(
                m,
                root + out * 0.7 - Vec3::Y * 0.76,
                tip - out * 0.65,
                0.19,
                rgb(97, 70, 47),
            )?;
            // Clumps spill down the rim without growing into the walk.
            let normal = ((a + b) * 0.5 - self.centre).normalize();
            for j in 0..3 {
                let t = 0.22 + 0.09 * j as f32 + 0.19 * (i % 3) as f32;
                ivy(m, a.lerp(b, t) + normal * 0.16 - sill, normal, i * 5 + j)?;
            }
        }

        for (i, x) in [-1.95, 1.93].into_iter().enumerate() {
            planter(m, self.at(x, d) - Vec3::Y * 0.28, i + 2)?;
        }

        // Two separate runs leave the entire mouths of both links clear.
        let half = WIDTH * 0.5;
        rail(m, boxes, &[corners[0], corners[1], self.at(half, d)])?;
        rail(
            m,
            boxes,
            &[
                self.at(-half, d),
                corners[2],
                corners[3],
                corners[4],
                corners[5],
                corners[6],
                corners[7],
                self.at(d, self.approach - half),
            ],
        )
    }
}

// From below the bridge, the amber wicker catches the sky. Long pendants
// hang entirely below the edge joist, leaving the floors and rails open.
pub(super) fn planter(m: &mut Mesh, anchor: Vec3, seed: usize) -> EngineResult<()> {
    use crate::pineward::{
        bower::rib,
        canopy::{ray, spray},
    };
    let phase = seed as f32 * 2.4;
    let centre = anchor - Vec3::Y * (0.66 + 0.12 * phase.sin());
    let ochre = rgb(187, 121, 55);
    for j in 0..3 {
        let out = ray(phase + j as f32 * std::f32::consts::TAU / 3.);
        beam(m, anchor, centre + out * 0.215, 0.023, ochre)?;
    }
    rib(
        m,
        Mat4::IDENTITY,
        &[centre - Vec3::Y * 0.19, centre - Vec3::Y * 0.13, centre],
        0.136,
        0.23,
        rgb(142, 72, 37),
    )?;
    rib(
        m,
        Mat4::IDENTITY,
        &[centre - Vec3::Y * 0.042, centre + Vec3::Y * 0.012],
        0.247,
        0.244,
        ochre,
    )?;
    for j in 0..11 {
        let out = ray(phase + j as f32 * 2.4);
        let tint = rgb(69, 116, 43).lerp(rgb(191, 185, 69), 0.28 + 0.23 * out.z);
        let bend = centre + out * 0.235 + Vec3::Y * (0.11 + 0.065 * out.x);
        let tip = centre + out * (0.425 + 0.05 * out.x) - Vec3::Y * (0.35 + 0.25 * out.z);
        spray(m, centre, bend, 0.108, tint)?;
        spray(m, bend, tip, 0.088, tint)?;
    }
    Ok(())
}

/// Short, uneven sprays of leaves hang from the exposed end grain.
pub(super) fn ivy(m: &mut Mesh, tip: Vec3, out: Vec3, seed: usize) -> EngineResult<()> {
    let across = out.cross(Vec3::Y);
    let mut at = tip;
    for i in 0..(5 + seed % 4) {
        let sway = ((seed + i * 7) as f32).sin();
        let next = at + across * (0.04 * sway) - Vec3::Y * 0.115;
        beam(m, at, next, 0.021, rgb(73, 78, 35))?;
        let dir = if i % 2 == 0 { 1. } else { -1. };
        let stem = across * (dir * (0.10 + 0.04 * sway)) - Vec3::Y * 0.12;
        let mid = at + stem * 0.45 + out * 0.05;
        let rib = stem.cross(out) * 0.32;
        let color = if dir > 0. {
            rgb(85, 109, 43)
        } else {
            rgb(117, 129, 55)
        };
        quad(
            m,
            &Mat4::IDENTITY,
            [at, mid + rib, at + stem, mid - rib],
            out,
            color,
        )?;
        at = next;
    }
    Ok(())
}

pub(super) fn contains(p: Vec3, x: f32, z: f32) -> bool {
    let dx = x - p.x;
    let dz = z - p.z;
    if dx.abs() > RADIUS || dz.abs() > RADIUS {
        return false;
    }
    let deck = Deck::new(p);
    dx.abs() <= deck.edge(dx * deck.inward.x, dz * deck.front.z)
}

pub(super) fn deck(m: &mut Mesh, boxes: &mut Boxes, p: Vec3) -> EngineResult<()> {
    let deck = Deck::new(p);
    deck.floor(boxes);
    deck.boards(m)?;
    deck.rim(m, boxes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cut_corners_never_leave_an_invisible_floor() {
        for p in PERCHES {
            let deck = Deck::new(p);
            let mut boxes = Vec::new();
            deck.floor(&mut boxes);
            let local: Vec<_> = boxes
                .iter()
                .map(|(at, half)| (at.to_matrix().inverse(), *half))
                .collect();
            for i in -20..=20 {
                for j in -20..=20 {
                    let at = deck.at(i as f32 * 0.207, j as f32 * 0.207);
                    let supported = local.iter().any(|(inv, half)| {
                        (inv.transform_point3(at).abs() - *half).max_element() < 0.0001
                    });
                    assert_eq!(contains(p, at.x, at.z), supported, "{at:?}");
                }
            }
        }
    }
}
