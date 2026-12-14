//! Quarantine cloister. Build once during loading, in road coordinates.
use super::{Site, GATE, HEIGHT, WIDTH};
use crate::{land::quad, towns::landmarks::beam};
use engine::{
    masonry::{Architecture, Masonry},
    prelude::*,
};

use solvane_areas::noise::Rng;

mod dressing;

/// Mutate only via Builder::build. Sight, walk raster and physics share solids.
pub(super) struct Stone {
    pub(super) pieces: Vec<(PreparedMesh, Place)>,
    pub(super) solids: Vec<(Place, Vec3)>,
    lamps: Vec<Lamp>,
    aisles: Vec<Aisle>,
}

// Only the covered walks are rooms. Their stone shells and exterior trim
// stay visible from the yard even when none of the apertures face the eye.
struct Aisle {
    room: Room,
    doors: Vec<[Vec3; 4]>,
    breaches: Vec<RainBreach>,
    fittings: (PreparedMesh, Place),
}

impl Stone {
    pub(super) fn prepare(site: Site) -> EngineResult<Self> {
        Builder {
            site,
            out: Self {
                pieces: vec![],
                solids: vec![],
                lamps: vec![],
                aisles: vec![],
            },
            layer: crate::material_assets::layer(
                crate::land::textures_dir().join("concord_face"),
                1.4,
            )?,
            cut: Masonry {
                course: [0.37, 0.54],
                block: [0.64, 1.18],
                depth: 0.16,
                // Architecture recesses mortar just 8 mm. Keep the faces
                // proud of it except along their edges and broken corners.
                joint: 0.008,
                chamfer: 0.006,
                chipped: 0.58,
                variation: 0.56,
                ..Default::default()
            },
            seed: 4710,
            trim: Mesh::new(),
            bronze: Mesh::new(),
            lights: Mesh::new(),
        }
        .build()
    }

    pub(super) fn spawn(self, world: &mut World) -> EngineResult<()> {
        for (mesh, place) in self.pieces {
            let lod = world.spawn_lod_prepared(vec![(mesh, 360.)])?;
            world.set_lod_places(lod, &[place])?;
        }
        for (place, half) in self.solids {
            world.add_collider_box(place, half)?;
        }
        for aisle in self.aisles {
            let id = world.add_room(aisle.room)?;
            for corners in aisle.doors {
                world.add_opening(Opening::door(id, None, corners), true)?;
            }
            for breach in aisle.breaches {
                world.add_rain_breach(breach)?;
            }
            let (mesh, p) = aisle.fittings;
            let item = world.place_prepared(mesh, p)?;
            world.set_room(item, Some(id))?;
        }
        for lamp in self.lamps {
            world.add_lamp(lamp)?;
        }
        Ok(())
    }
}

struct Builder {
    site: Site,
    out: Stone,
    layer: TextureLayer,
    cut: Masonry,
    seed: u32,
    trim: Mesh,
    bronze: Mesh,
    lights: Mesh,
}

impl Builder {
    // Unlike the Keep's axis-aligned base, the entire abbey turns with the
    // road. Use the same composed pose for blocks, solids and the aperture.
    fn mount(&mut self, part: Architecture, pose: Place) -> EngineResult<Option<[Vec3; 4]>> {
        let transform = pose.to_matrix();
        for &(mut b, half) in part.solids() {
            b.position = transform.transform_point3(b.position);
            b.yaw_degrees += pose.yaw_degrees;
            let roundoff = b.position.abs().max_element() * f32::EPSILON;
            self.out.solids.push((b, half + Vec3::splat(roundoff)));
        }
        let aperture = part
            .opening()
            .map(|corners| corners.map(|p| transform.transform_point3(p)));
        self.limestone(
            part.into_mesh(),
            pose,
            Growth {
                moss: 0.11,
                // Rosettes retain full contrast even at low density.
                lichen: 0.019,
                stains: 0.41,
            },
        )?;
        self.seed += 1;
        Ok(aperture)
    }

    fn limestone(&mut self, mut mesh: Mesh, mut pose: Place, growth: Growth) -> EngineResult<()> {
        pose.tint = rgb(228, 223, 215);
        self.layer.apply_scaled(&mut mesh, 1.4)?;
        mesh.set_growth(growth)?;
        self.out.pieces.push((mesh.prepare(), pose));
        Ok(())
    }

    fn wall(&mut self, [u, h, v]: [f32; 3], size: [f32; 3], yaw: f32) -> EngineResult<()> {
        self.mount(
            Architecture::slab(size.into(), &self.cut, self.seed)?,
            self.site.place(u, h, v, yaw),
        )?;
        Ok(())
    }

    fn arch(
        &mut self,
        [u, h, v]: [f32; 3],
        size: [f32; 3],
        yaw: f32,
        [span, spring, rise]: [f32; 3],
    ) -> EngineResult<[Vec3; 4]> {
        let part = Architecture::pointed(size.into(), span, spring, rise, &self.cut, self.seed)?;
        Ok(self
            .mount(part, self.site.place(u, h, v, yaw))?
            .expect("pointed arch aperture"))
    }

    fn build(mut self) -> EngineResult<Stone> {
        self.flags()?;
        self.arch([0., 0., 0.], [10., 10.6, 1.15], 0., [7.4, 5.25, 4.55])?;
        for s in [-1., 1.] {
            self.wall([s * 11., 0., 0.], [12., 6.9, 1.], 0.)?;
            self.wall([s * 16.8, 0., 17.], [33., 7.3, 0.7], 90.)?;
            self.wall([s * 4.85, 0., 0.], [1.15, 11.3, 1.85], 0.)?;
            self.wall([s * 4.85, 11.3, 0.], [1.42, 0.34, 2.1], 0.)?;
            self.finial(Vec3::new(s * 4.85, 11.64, 0.), 1.35)?;
        }
        self.wall([0., 10.6, 0.], [8.65, 0.36, 1.4], 0.)?;
        // A roof seals the former quarantine cells beside the passage.
        self.wall([-13.65, 6.45, 17.], [22., 0.42, 6.], 90.)?;
        for v in [6.36, 27.64] {
            self.wall([-13.65, 0., v], [6., 6.45, 0.72], 0.)?;
        }
        self.aisle(false)?;
        self.aisle(true)?;
        self.rear()?;
        self.greenhouse()?;
        self.vines()?;
        self.bronze.set_surface_material(SurfaceMaterial {
            metallic: 0.62,
            roughness: 0.43,
            ..SurfaceMaterial::METAL
        });
        self.lights.set_surface_material(SurfaceMaterial {
            emission: 2.,
            ..SurfaceMaterial::GLOWING
        });
        let pose = self.site.place(0., 0., 0., 0.);
        for mesh in [self.trim, self.bronze, self.lights] {
            self.out.pieces.push((mesh.prepare(), pose));
        }
        Ok(self.out)
    }

    // One bearing surface under the joints. No per-flag obstacles in the
    // walk map and no interference with the raised sun laid by Light.
    fn flags(&mut self) -> EngineResult<()> {
        let mut flags = Mesh::new();
        // A dark continuous bed under the bevels. Open joints never
        // reveal the terrain, even at grazing angles through the gate.
        flags.add_box([0., -0.05, 17.], [34., 0.12, 34.], rgb(83, 80, 77))?;
        let mut rng = Rng::new(self.seed.into());
        for row in 0..40 {
            let v = (row as f32 + 0.5) * 0.85;
            let mut u = -17.;
            while u < 17. {
                let mut end = u + rng.range([0.72, 1.49]);
                if end > 16.54 {
                    end = 17.;
                }
                let shade = rng.count([170, 223]) as u8;
                let centre = Vec3::new((u + end) * 0.5, 0.008, v);
                let x = Vec3::X * ((end - u) * 0.5 - 0.007);
                let z = Vec3::Z * 0.417;
                flake(
                    &mut flags,
                    centre,
                    x,
                    z,
                    0.022,
                    rgb(shade, shade - 3, shade - 7),
                    &mut rng,
                )?;
                u = end;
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
                    flake(&mut flags, p, x, z, rise, colour, &mut rng)?;
                }
                v += rng.range([0.72, 2.8]);
            }
        }
        // Upward faces attract thick moss even for a trace of growth.
        // Footfall wears the entire paving clean, leaving the cut visible.
        self.limestone(flags, self.site.place(0., 0., 0., 0.), Growth::default())?;
        self.out.solids.push((
            self.site.place(0., -0.05, 17., 0.),
            Vec3::new(17., 0.08, 17.),
        ));
        Ok(())
    }

    fn aisle(&mut self, garden: bool) -> EngineResult<()> {
        let (u, span, spring, rise) = if garden {
            (GATE[0], WIDTH, 4.2, 3.55)
        } else {
            (13.9, 5.1, 5.4, 3.05)
        };
        let site = self.site;
        let rotation = Quat::from_rotation_y(site.yaw().to_radians());
        let top = spring + rise;
        let room = Room::new(
            site.point(u, top * 0.5, 17.),
            [span * 0.5, top * 0.5 + 0.1, 11.],
        )
        .rotated(rotation);
        let mut doors = vec![];
        let mut breaches = vec![];
        for (v, dir) in [(6., Vec3::Z), (28., -Vec3::Z)] {
            let edge = site.point(u, 0., v);
            let half = rotation * Vec3::X * (0.5 * span);
            let up = Vec3::Y * top;
            doors.push([edge - half, edge + half, edge + half + up, edge - half + up]);
            let height = if garden && v < GATE[1] {
                HEIGHT
            } else {
                spring
            };
            breaches.push(
                RainBreach::new(
                    edge + Vec3::Y * height * 0.5,
                    rotation * dir,
                    Vec2::new(span, height),
                )
                .strength(0.36),
            );
        }
        if garden {
            for s in [-1., 1.] {
                self.wall(
                    [u + s * (span * 0.5 + 0.35), 0., 17.],
                    [22., spring, 0.7],
                    90.,
                )?;
            }
            self.wall([u, HEIGHT, GATE[1]], [span, spring - HEIGHT, 0.68], 0.)?;
            // Pocket for the lifted portcullis, visible as a stepped head beneath the vault.
            for (base, width, height) in [(spring, span, 1.4), (spring + 1.4, span - 1., 1.16)] {
                self.wall([u, base, GATE[1]], [width, height, 0.72], 0.)?;
            }
        } else {
            for i in 0..4 {
                let v = 8.75 + i as f32 * 5.5;
                doors.push(self.arch([11., 0., v], [5.5, 5.4, 0.72], 90., [4.54, 2.52, 2.58])?);
                breaches.push(
                    RainBreach::new(
                        site.point(11., 1.4, v),
                        rotation * Vec3::X,
                        Vec2::new(4.5, 2.8),
                    )
                    .strength(0.42),
                );
            }
            for i in 0..=4 {
                self.linen(6. + 5.5 * i as f32, i)?;
            }
        }
        self.mount(
            Architecture::vault(span, rise, 22., 0.47, &self.cut, self.seed)?,
            site.place(u, spring, 17., 0.),
        )?;
        let fittings = self.pendants(u, top)?;
        self.out.aisles.push(Aisle {
            room,
            doors,
            breaches,
            fittings: (fittings.prepare(), site.place(0., 0., 0., 0.)),
        });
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
) -> EngineResult<()> {
    let offsets = [-x - z, -x + z, x + z, x - z];
    let base = offsets.map(|d| p + d);
    let bevel = (x.length().min(z.length()) * 0.65).min(0.06);
    let top = offsets.map(|d| {
        let wear = rng.range([0.13, 1.]) * bevel;
        p + d + Vec3::Y * rise
            - (x.normalize() * x.dot(d).signum() + z.normalize() * z.dot(d).signum()) * wear
    });
    quad(mesh, &Mat4::IDENTITY, top, Vec3::Y, face)?;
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
    Ok(())
}
