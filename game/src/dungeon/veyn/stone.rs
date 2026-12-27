//! Quarantine cloister. Build once during loading, in road coordinates.
use super::{Site, GATE, HEIGHT, WIDTH};
use crate::{dungeon::linen, land::quad, towns::landmarks::beam};
use engine::{
    masonry::{Architecture, Masonry},
    prelude::*,
};

mod candles;
pub(super) mod choir;
mod crypt;
mod dressing;
mod glass;
mod herbs;
mod paving;

/// Mutate only via Builder::build. Sight, walk raster and physics share solids.
#[derive(engine_shelf::Keep)]
pub(super) struct Stone {
    pub(super) pieces: Vec<(PreparedMesh, Place)>,
    pub(super) solids: Vec<(Place, Vec3)>,
    pub(super) fringe: Vec<(PreparedMesh, PreparedMesh, Place)>,
    pub(super) lamps: Vec<Lamp>,
    aisles: Vec<Aisle>,
    ties: linen::Ties,
}

// Only the covered walks are rooms. Their stone shells and exterior trim
// stay visible from the yard even when none of the apertures face the eye.
#[derive(engine_shelf::Keep)]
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
                fringe: vec![],
                lamps: vec![],
                aisles: vec![],
                ties: linen::Ties::new(linen::Dye::Indigo),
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
        for (near, far, place) in self.fringe {
            let lod = world.spawn_lod_prepared(vec![(near, 54.), (far, 185.)])?;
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
        self.ties.spawn(world)?;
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
    fn mount(
        &mut self,
        part: Architecture,
        pose: Place,
        lip: Option<Vec3>,
    ) -> EngineResult<Option<[Vec3; 4]>> {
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
        // The aqueduct's ledge builder tests the final stone under every root.
        // Leave the vault interior and buried wall tops bare.
        if let Some(size) = lip {
            if let Some(growth) =
                crate::land::masonry_ledge(part.mesh(), size, 0.51, Some(0.17), self.seed)
            {
                if growth.far.point_count() > 0 {
                    self.out
                        .fringe
                        .push((growth.near.prepare(), growth.far.prepare(), pose));
                }
            }
        }
        self.limestone(
            part.into_mesh(),
            pose,
            Growth {
                moss: 0.60,
                // Rosettes retain full contrast even at low density.
                lichen: 0.043,
                stains: 0.85,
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
            // Broad freestanding curtain walls and the gate cap are exposed.
            (h >= 0. && size[0] >= 5. && (size[1] >= 5.8 || h >= 10.)).then(|| size.into()),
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
            .mount(
                part,
                self.site.place(u, h, v, yaw),
                // The little arches meet the vault along the back of their lip.
                (h == 0. && size[1] < 10.).then(|| size.into()),
            )?
            .expect("pointed arch aperture"))
    }

    fn build(mut self) -> EngineResult<Stone> {
        let floor_seed = self.seed;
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
        self.herbs()?;
        self.choir()?;
        self.candles()?;
        // The paving ages against the finished wall and pier footprints.
        self.crypt()?;
        self.flags(floor_seed)?;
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
                self.linen(6. + 5.5 * i as f32)?;
            }
        }
        self.mount(
            Architecture::vault(span, rise, 22., 0.47, &self.cut, self.seed)?,
            site.place(u, spring, 17., 0.),
            None,
        )?;
        let fittings = self.pendants(u, top, [10.5, 17., 23.5])?;
        self.out.aisles.push(Aisle {
            room,
            doors,
            breaches,
            fittings: (fittings.prepare(), site.place(0., 0., 0., 0.)),
        });
        Ok(())
    }
}
