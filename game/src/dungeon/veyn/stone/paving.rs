//! Age paving from the actual masonry above it. Mutate only via Builder::flags.
use super::*;
use solvane_areas::noise::{noise2, smoothstep, Rng};

// Inverses are relative to the abbey, so a change of road yaw turns the
// damp margins with the wall feet. Ignore lintels and raised gate pockets.
struct Footprints(Vec<(Mat4, Vec2)>);

impl Footprints {
    fn new(origin: Place, solids: &[(Place, Vec3)]) -> Self {
        let local = origin.to_matrix();
        Self(
            solids
                .iter()
                .filter(|(p, half)| p.position.y - half.y <= origin.position.y + 0.03)
                .map(|(p, half)| (p.to_matrix().inverse() * local, Vec2::new(half.x, half.z)))
                .collect(),
        )
    }

    fn damp(&self, p: Vec3) -> f32 {
        let nearest = self
            .0
            .iter()
            .map(|(inv, half)| {
                let at = inv.transform_point3(p);
                (Vec2::new(at.x, at.z).abs() - *half)
                    .max(Vec2::ZERO)
                    .length_squared()
            })
            .fold(f32::INFINITY, f32::min)
            .sqrt();
        let spread = 1.12 + 0.73 * noise2(517, p.x * 0.68, p.z * 0.68);
        1. - smoothstep(0.12, spread, nearest)
    }
}

impl Builder {
    // One bearing surface under the joints. No per-flag obstacles in the
    // walk map and no interference with the raised sun laid by Light.
    pub(super) fn flags(&mut self, seed: u32) -> EngineResult<()> {
        let origin = self.site.place(0., 0., 0., 0.);
        let feet = Footprints::new(origin, &self.out.solids);
        let mut flags = Mesh::new();
        let mut joints = Mesh::new();
        let mut wear = Rng::new(u64::from(seed) ^ 0xFEED);
        // A dark continuous bed under the bevels. Open joints never
        // reveal the terrain, even at grazing angles through the gate.
        let mut rng = Rng::new(seed.into());
        use super::super::Cloister;
        for ([left, right, start, end_v], floor) in Cloister::COURTS
            .into_iter()
            .chain(Cloister::DRAIN_LANE)
            .chain([[-15., -11., 64., 66.], [11., 15., 64., 66.]])
            .map(|r| (r, 0.))
            .chain(
                [
                    [-15., -11., 82., 83.],
                    [11., 15., 82., 83.],
                    [-15.5, 15.5, 83., 89.],
                    [-1.8, 1.8, 82.6, 83.],
                    [-2., 2., 89., 95.],
                    [-10., 10., 95., 117.],
                ]
                .map(|r| (r, Cloister::CRYPT_FLOOR)),
            )
        {
            let w = right - left;
            let d = end_v - start;
            let cx = (left + right) * 0.5;
            let cz = (start + end_v) * 0.5;
            flags.add_box([cx, floor - 0.05, cz], [w, 0.12, d], rgb(83, 80, 77))?;
            self.out.solids.push((
                self.site.place(cx, floor - 0.05, cz, 0.),
                Vec3::new(w * 0.5, 0.08, d * 0.5),
            ));
            let rows = (d / 0.85).round() as usize;
            let step = d / rows as f32;
            for row in 0..rows {
                let v = start + (row as f32 + 0.5) * step;
                let mut u = left;
                while u < right {
                    let mut end = u + rng.range([0.72, 1.49]);
                    if end > right - 0.46 {
                        end = right;
                    }
                    let shade = rng.count([170, 223]) as u8;
                    let centre = Vec3::new((u + end) * 0.5, floor + 0.008, v);
                    let x = Vec3::X * ((end - u) * 0.5 - 0.007);
                    let z = Vec3::Z * (step * 0.5 - 0.008);
                    let damp = feet.damp(centre);
                    let shade = rgb(shade, shade - 3, shade - 7)
                        .lerp(
                            rgb(99, 93, 85),
                            (0.12 + noise2(671, centre.x * 0.36, v * 0.36) * 0.43).max(0.),
                        )
                        .lerp(rgb(86, 87, 62), 0.66 * damp);
                    let shade = if floor < 0. || left == Cloister::NAVE[0] {
                        shade.lerp(rgb(38, 48, 57), 0.73)
                    } else {
                        shade
                    };
                    let top = flake(
                        if damp > 0.15 && wear.chance(damp) {
                            &mut joints
                        } else {
                            &mut flags
                        },
                        centre,
                        x,
                        z,
                        0.022,
                        shade,
                        &mut rng,
                    )?;
                    // Only the bevels can grow moss.
                    // Keep the flag crown bare even when its edge is covered.
                    if wear.chance(0.21) {
                        fracture(&mut flags, top, shade, &mut wear)?;
                    } else {
                        quad(&mut flags, &Mat4::IDENTITY, top, Vec3::Y, shade)?;
                    }
                    u = end;
                }
            }
        }
        // Windrows against the long outside wall and the garden returns.
        // Leave the ledger and the gate sweep clear. The widest flake
        // stays within half a metre of the wall, off the walked flags.
        for (u, dir, stop) in [
            (16.45, -1., 23.),
            (GATE[0] + WIDTH * 0.5, -1., 27.),
            (GATE[0] - WIDTH * 0.5, 1., 27.),
            (GATE[0] + WIDTH * 0.5 + 0.7, 1., 27.),
        ] {
            let mut v = 8.;
            while v < stop {
                for _ in 0..rng.count([5, 13]) {
                    let p = Vec3::new(
                        u + dir * (0.06 + 0.32 * rng.f32().powi(2)),
                        0.008,
                        v + rng.range([-0.44, 0.44]),
                    );
                    let (s, c) = rng.range([0., std::f32::consts::PI]).sin_cos();
                    let x = Vec3::new(c, 0., s) * rng.range([0.026, 0.087]);
                    let z = x.cross(Vec3::Y) * rng.range([0.38, 0.81]);
                    let colour = rgb(124, 92, 56).lerp(rgb(225, 210, 181), rng.f32());
                    let rise = rng.range([0.031, 0.065]);
                    let top = flake(&mut flags, p, x, z, rise, colour, &mut rng)?;
                    quad(&mut flags, &Mat4::IDENTITY, top, Vec3::Y, colour)?;
                }
                v += rng.range([0.72, 2.8]);
            }
        }
        self.limestone(flags, origin, Growth::default())?;
        if joints.point_count() > 0 {
            self.limestone(
                joints,
                origin,
                Growth {
                    moss: 0.64,
                    lichen: 0.,
                    stains: 0.,
                },
            )?;
        }
        Ok(())
    }
}

// Both worn flags and smaller spalls have a level crown and four
// uneven chips. No underside, the base sinks into the paving below.
fn flake(
    mesh: &mut Mesh,
    p: Vec3,
    x: Vec3,
    z: Vec3,
    rise: f32,
    face: Color,
    rng: &mut Rng,
) -> EngineResult<[Vec3; 4]> {
    let offsets = [-x - z, -x + z, x + z, x - z];
    let base = offsets.map(|d| p + d);
    let bevel = (x.length().min(z.length()) * 0.65).min(0.06);
    let top = offsets.map(|d| {
        let wear = rng.range([0.13, 1.]) * bevel;
        p + d + Vec3::Y * rise
            - (x.normalize() * x.dot(d).signum() + z.normalize() * z.dot(d).signum()) * wear
    });
    let edge = face.lerp(rgb(66, 60, 53), 0.47);
    for i in 0..4 {
        let j = (i + 1) % 4;
        let normal = (base[j] - base[i]).cross(top[i] - base[i]);
        quad(
            mesh,
            &Mat4::IDENTITY,
            [base[i], base[j], top[j], top[i]],
            normal,
            edge,
        )?;
    }
    Ok(top)
}

// Split the actual stone around a tapered, irregular fissure. The bed
// shows through the gap, with no coplanar decal or added walking surface.
fn fracture(mesh: &mut Mesh, mut top: [Vec3; 4], face: Color, rng: &mut Rng) -> EngineResult<()> {
    top.rotate_left(rng.count([0, 3]) as usize);
    let far = face.lerp(rgb(92, 85, 76), rng.range([0.06, 0.30]));
    let from = rng.range([0.22, 0.78]);
    let to = rng.range([0.22, 0.78]);
    let mut prev = [Vec3::ZERO; 4];
    for i in 0..=6 {
        let t = i as f32 / 6.;
        let left = top[0].lerp(top[1], t);
        let right = top[3].lerp(top[2], t);
        let offset = from + (to - from) * t + rng.range([-0.09, 0.09]);
        let cut = left.lerp(right, offset);
        let w = (right - left).normalize() * rng.range([0.002, 0.009]);
        let row = [left, cut - w, cut + w, right];
        if i > 0 {
            for (j, colour) in [(0, face), (2, far)] {
                quad(
                    mesh,
                    &Mat4::IDENTITY,
                    [prev[j], row[j], row[j + 1], prev[j + 1]],
                    Vec3::Y,
                    colour,
                )?;
            }
        }
        prev = row;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_grounded_stone_dampens_the_paving() {
        let base = Place::new(45., 9., 170.).with_yaw_deg(39.);
        let at = |y| Place::new(45., y, 170.).with_yaw_deg(39.);
        let pier = (at(11.), Vec3::new(0.4, 2., 3.));
        let lintel = (at(12.), Vec3::new(6., 0.6, 3.));
        let feet = Footprints::new(base, &[pier, lintel]);
        assert!(feet.damp(Vec3::new(0.49, 0., 2.8)) > 0.98);
        assert_eq!(feet.damp(Vec3::new(3., 0., 0.)), 0.);
        assert_eq!(Footprints::new(base, &[lintel]).damp(Vec3::ZERO), 0.);
        let src = include_str!("../stone.rs");
        assert!(src.contains("crate::land::masonry_ledge("));
        assert!(!src.contains("LedgeGrowth::new("));
    }
}
