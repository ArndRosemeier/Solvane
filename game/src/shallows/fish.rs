//! One shared swim cycle per silhouette. All lengths are fractions of a
//! nose-to-tail metre, facing +Z. Pigment is applied per place at draw time.

use engine::prelude::*;
use std::f32::consts::TAU;

pub(super) const PHASES: usize = 8;

const FORKTAIL: usize = 0;
const BUTTONFISH: usize = 1;
const LONGFIN: usize = 2;

pub(super) fn tint(species: usize, variant: usize) -> Color {
    let (r, g, b) = [
        [(192, 230, 255), (255, 161, 98), (127, 218, 172), (255, 122, 48), (62, 116, 255), (255, 214, 44)],
        [(255, 228, 70), (255, 138, 96), (87, 241, 229), (255, 196, 40), (96, 92, 226), (255, 214, 44)],
        [(240, 203, 141), (183, 197, 108), (163, 187, 217), (222, 170, 120), (150, 160, 170), (240, 210, 90)],
    ][species][variant];
    rgb(r, g, b)
}

pub(super) fn mesh(species: usize, phase: usize) -> EngineResult<Mesh> {
    let mut fish = Fish {
        species,
        angle: TAU * phase as f32 / PHASES as f32,
        mesh: Mesh::new(),
    };
    fish.body()?;
    fish.fins()?;
    fish.mesh.set_surface_material(SurfaceMaterial {
        roughness: if species == FORKTAIL { 0.29 } else { 0.46 },
        metallic: 0.16,
        ..Default::default()
    });
    Ok(fish.mesh)
}

// Cross sections in millimetres. Paired stations define the lips, gill
// cover, bars and peduncle. A longfin carries most of its mass in its head.
const Z: [i16; 15] = [
    490, 470, 370, 272, 248, 229, 164, 112, 62, -10, -63, -118, -173, -218, -305,
];
const WIDTH: [[i16; 15]; 3] = [
    [14, 26, 52, 63, 61, 64, 67, 67, 63, 57, 48, 37, 29, 21, 12],
    [16, 29, 64, 79, 78, 82, 88, 88, 85, 78, 68, 55, 42, 30, 17],
    [
        39, 67, 108, 116, 113, 113, 106, 98, 89, 77, 65, 53, 42, 34, 24,
    ],
];
const HEIGHT: [[i16; 15]; 3] = [
    [8, 24, 66, 89, 88, 94, 103, 105, 103, 95, 78, 61, 45, 33, 22],
    [
        12, 31, 119, 189, 196, 209, 240, 249, 249, 237, 214, 178, 135, 85, 39,
    ],
    [11, 33, 78, 85, 82, 84, 83, 81, 78, 71, 66, 60, 53, 47, 37],
];

struct Fish {
    species: usize,
    angle: f32,
    mesh: Mesh,
}

impl Fish {
    // Propagate the stroke from behind the gills to the trailing edges.
    // The eyes and jaw stay steady while each successive section flexes.
    fn stroke(&self, z: f32) -> f32 {
        let t = ((0.24 - z) / 0.74).max(0.0);
        let amplitude = [0.12, 0.075, 0.096][self.species];
        amplitude * t * t * (self.angle - 4.0 * t).sin()
    }

    fn point(&mut self, mut p: Vec3, colour: Color) -> EngineResult<PointId> {
        p.x += self.stroke(p.z);
        let id = self.mesh.add_point(p)?;
        self.mesh.set_point_color(id, colour)?;
        Ok(id)
    }

    fn scales(&self, station: usize, side: usize) -> Color {
        let ink = rgb(28, 33, 43);
        match (self.species, station, side) {
            // Lip cleft and dark crescent under the gill cover.
            (_, 0, _) | (_, 1, 0 | 6) | (_, 4, 0 | 1 | 5..=7 | 11) => ink,
            (BUTTONFISH, 6 | 7 | 9 | 10 | 12 | 13, 0..=7 | 11) => ink,
            (FORKTAIL, _, 0 | 6) => Color::WHITE,
            (FORKTAIL, _, 1 | 5) => rgb(43, 61, 83),
            (LONGFIN, _, 0..=6) if (station * 3 + side * 2) % 7 < 2 => rgb(53, 50, 45),
            (_, _, 2..=4) => rgb(121, 142, 152),
            (_, _, 8..=10) => Color::WHITE,
            _ => rgb(213, 214, 215),
        }
    }

    fn body(&mut self) -> EngineResult<()> {
        const SIDES: usize = 12;
        let nose = self.point(Vec3::Z * 0.5, Color::BLACK)?;
        let mut previous = [nose; SIDES];
        for (station, z) in Z.into_iter().enumerate() {
            let width = WIDTH[self.species][station] as f32;
            let height = HEIGHT[self.species][station] as f32;
            let mut ring = [nose; SIDES];
            for (i, id) in ring.iter_mut().enumerate() {
                let (y, x) = (TAU * i as f32 / SIDES as f32).sin_cos();
                let sweep = match station {
                    3..=5 => 46.0 * y * y,
                    6..=13 if self.species == BUTTONFISH => 29.0 * y,
                    _ => 0.0,
                };
                let p = Vec3::new(x * width, y * height, z as f32 + sweep) * 0.001;
                *id = self.point(p, self.scales(station, i))?;
            }
            for i in 0..SIDES {
                let j = (i + 1) % SIDES;
                if station == 0 {
                    self.mesh.add_triangle(nose, ring[i], ring[j])?;
                } else {
                    self.mesh
                        .add_quad(previous[i], ring[i], ring[j], previous[j])?;
                }
            }
            previous = ring;
        }
        let root = self.point(-Vec3::Z * 0.33, rgb(107, 124, 129))?;
        for i in 0..SIDES {
            self.mesh
                .add_triangle(root, previous[(i + 1) % SIDES], previous[i])?;
        }
        for side in [-1.0, 1.0] {
            self.eye(side)?;
        }
        Ok(())
    }

    fn eye(&mut self, side: f32) -> EngineResult<()> {
        let width = WIDTH[self.species][2] as f32 * 0.001;
        let height = HEIGHT[self.species][2] as f32 * 0.001;
        let centre = Vec3::new(side * width * 0.91, height * 0.37, 0.37);
        let radius = [0.024, 0.042, 0.033][self.species];
        let normal = Vec3::new(side, 0.29, 0.28).normalize();
        let up = normal.cross(-Vec3::Z * side).normalize();
        let across = normal.cross(up);
        let pupil = self.point(centre + normal * radius * 0.56, Color::BLACK)?;
        let mut outer = [pupil; 8];
        let mut inner = [pupil; 8];
        for i in 0..8 {
            let (s, c) = (TAU * i as f32 / 8.0).sin_cos();
            let ray = (up * c + across * s) * radius;
            outer[i] = self.point(centre + ray - normal * radius * 0.23, rgb(255, 217, 115))?;
            let iris = centre + ray * 0.63 + normal * radius * 0.35;
            inner[i] = self.point(iris, if i == 0 { Color::WHITE } else { Color::BLACK })?;
        }
        for i in 0..8 {
            let j = (i + 1) % 8;
            self.mesh.add_quad(outer[i], outer[j], inner[j], inner[i])?;
            self.mesh.add_triangle(pupil, inner[i], inner[j])?;
        }
        Ok(())
    }

    // A fan of rays with a raised ridge on each face, tapering to a
    // scalloped rim. Only the rim is shared between the two faces.
    fn fan(&mut self, base: Vec3, ridge: Vec3, rim: &[Vec3]) -> EngineResult<()> {
        let shadow = rgb(78, 91, 104);
        let front = (rim[0] - base).cross(rim[1] - base);
        let ridge = ridge * front.dot(ridge).signum();
        let a = self.point(base + ridge, shadow)?;
        let b = self.point(base - ridge, shadow)?;
        let mut last = None;
        for (i, &tip) in rim.iter().enumerate() {
            let colour = if i % 2 == 0 {
                Color::WHITE
            } else {
                rgb(153, 165, 178)
            };
            let edge = self.point(tip, colour)?;
            if let Some(p) = last {
                self.mesh.add_triangle(a, p, edge)?;
                self.mesh.add_triangle(b, edge, p)?;
            }
            last = Some(edge);
        }
        Ok(())
    }

    fn fins(&mut self) -> EngineResult<()> {
        let tail = match self.species {
            FORKTAIL => [
                (0.023, -0.29),
                (0.157, -0.5),
                (0.084, -0.465),
                (0.041, -0.414),
                (0.0, -0.37),
            ],
            BUTTONFISH => [
                (0.043, -0.29),
                (0.141, -0.46),
                (0.087, -0.485),
                (0.052, -0.476),
                (0.0, -0.5),
            ],
            _ => [
                (0.038, -0.29),
                (0.087, -0.415),
                (0.085, -0.458),
                (0.046, -0.486),
                (0.0, -0.5),
            ],
        };
        let rim: Vec<_> = tail
            .iter()
            .map(|&(y, z)| Vec3::new(0.0, y, z))
            .chain(tail[..4].iter().rev().map(|&(y, z)| Vec3::new(0.0, -y, z)))
            .collect();
        self.fan(-Vec3::Z * 0.29, Vec3::X * 0.009, &rim)?;
        let dorsal = match self.species {
            FORKTAIL => [
                (0.095, 0.09),
                (0.184, -0.066),
                (0.126, -0.075),
                (0.089, -0.105),
                (0.037, -0.15),
            ],
            BUTTONFISH => [
                (0.184, 0.25),
                (0.317, 0.099),
                (0.306, -0.017),
                (0.259, -0.157),
                (0.072, -0.24),
            ],
            _ => [
                (0.079, 0.16),
                (0.219, -0.193),
                (0.141, -0.125),
                (0.177, -0.242),
                (0.043, -0.199),
            ],
        };
        let rim = dorsal.map(|(y, z)| Vec3::new(0.0, y, z));
        self.fan(Vec3::Y * 0.061, Vec3::X * 0.008, &rim)?;
        let ventral = rim.map(|p| Vec3::new(0.0, -p.y * 0.9, p.z * 0.69 - 0.074));
        self.fan(Vec3::new(0.0, -0.05, -0.088), Vec3::X * 0.006, &ventral)?;
        for side in [-1.0, 1.0] {
            let width = WIDTH[self.species][5] as f32 * 0.001;
            let reach = [0.067, 0.139, 0.161][self.species];
            let spread = reach * (0.83 + 0.17 * self.angle.cos());
            let lift = self.angle.sin() * reach * 0.29;
            let fin = |x, y, z| Vec3::new(side * (width + spread * x), y * reach + x * lift, z);
            self.fan(
                fin(-0.15, -0.1, 0.222),
                Vec3::Y * 0.007,
                &[
                    fin(-0.13, 0.0, 0.184),
                    fin(0.86, -0.06, 0.002),
                    fin(1.0, -0.38, 0.037),
                    fin(0.89, -0.61, 0.124),
                    fin(0.10, -0.37, 0.208),
                ],
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shoal_reef_and_bottom_fish_keep_distinct_silhouettes() -> EngineResult<()> {
        for phase in 0..PHASES {
            let mut size = [Vec3::ZERO; 3];
            for (species, span) in size.iter_mut().enumerate() {
                let fish = mesh(species, phase)?;
                let (lo, hi) = fish.bounds().unwrap();
                *span = hi - lo;
                assert!((span.z - 1.0).abs() < 0.001);
                assert!(fish.prepare().triangle_count() < 500);
            }
            assert!(size[BUTTONFISH].y > size[FORKTAIL].y * 1.5);
            assert!(size[LONGFIN].x > size[BUTTONFISH].x);
            assert!(size[FORKTAIL].x < size[BUTTONFISH].x);
        }
        Ok(())
    }

    #[test]
    fn stroke_moves_the_tail_without_shaking_the_head() {
        for species in [FORKTAIL, BUTTONFISH, LONGFIN] {
            let mut fish = Fish {
                species,
                angle: 0.0,
                mesh: Mesh::new(),
            };
            let left = fish.stroke(-0.5);
            assert!(left > 0.05);
            fish.angle = TAU / 2.0;
            assert!((fish.stroke(-0.5) + left).abs() < 0.001);
            assert_eq!(fish.stroke(0.37), 0.0);
        }
    }
}
