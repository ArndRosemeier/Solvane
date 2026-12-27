//! The estate's stone: the garden wall and gate, the terrace and its
//! stair, the kitchen garden, the fountain, the roofless servants' range,
//! the fallen east wing and the orangery's iron. Built once
//! while loading, in the estate's frame (see `super::Site`).
use super::{
    houses, Site, CHAPEL, EAST_WING, FOUNTAIN, HOUSE, KITCHEN_GARDEN, ORANGERY, ORANGERY_DOOR_YAW,
    SERVANTS,
};
use crate::{dungeon::linen, towns::landmarks::beam};
use engine::{
    masonry::{Architecture, Masonry},
    prelude::*,
};
use solvane_areas::continent::thornwall::{DEPTH, HALF_U, RISE, STEP_V, TOP_V};

mod range;

/// Mutate only via Stone::prepare. Sight, the walk raster and physics share
/// the solids.
#[derive(engine_shelf::Keep)]
pub(in crate::dungeon) struct Stone {
    pieces: Vec<(PreparedMesh, Place)>,
    /// Ivy: near and far levels, one place.
    fringe: Vec<(PreparedMesh, PreparedMesh, Place)>,
    rooms: houses::Rooms,
    ties: linen::Ties,
    garden: Option<super::garden::Garden>,
    ornaments: Option<super::ornaments::Ornaments>,
    pub(super) solids: Vec<(Place, Vec3)>,
}

impl Stone {
    pub(super) fn prepare(site: Site) -> EngineResult<Self> {
        let mut b = Builder {
            site,
            out: Self {
                pieces: vec![],
                fringe: vec![],
                rooms: houses::Rooms::default(),
                ties: linen::Ties::new(linen::Dye::Madder),
                garden: None,
                ornaments: None,
                solids: vec![],
            },
            // Grey limestone, as the paint-overs read it (concord_face went
            // brown under the estate's moss and stains).
            layer: crate::material_assets::layer(
                crate::land::textures_dir().join("limestone"),
                1.6,
            )?,
            cut: Masonry {
                course: [0.3, 0.46],
                block: [0.52, 1.05],
                depth: 0.16,
                joint: 0.01,
                chamfer: 0.02,
                chipped: 0.18,
                missing: 0.02,
                variation: 0.45,
                ..Default::default()
            },
            seed: 4810,
            rubble: Mesh::new(),
            ivy: IvyGrowth::new(
                Ivy {
                    sprig: 0.27,
                    hang: 1.6,
                    strands_per_m: 2.6,
                    color: rgb(92, 116, 58),
                    ..Ivy::default()
                },
                481,
            ),
            rng: engine::rng::SplitMix64(0x7408_0481),
            trim: Mesh::new(),
            iron: Mesh::new(),
            bronze: Mesh::new(),
        };
        b.build()?;
        b.out.rooms = houses::build(site, &mut b.out.pieces, &mut b.out.solids)?;
        b.out.garden = Some(super::garden::Garden::prepare(site, &mut b.out.solids)?);
        b.out.ornaments = Some(super::ornaments::Ornaments::prepare(
            site,
            &mut b.out.solids,
        )?);
        Ok(b.out)
    }

    pub(super) fn spawn(self, world: &mut World) -> EngineResult<()> {
        for (mesh, place) in self.pieces {
            let lod = world.spawn_lod_prepared(vec![(mesh, 420.)])?;
            world.set_lod_places(lod, &[place])?;
        }
        self.rooms.spawn(world)?;
        self.ties.spawn(world)?;
        for (place, half) in self.solids {
            world.add_collider_box(place, half)?;
        }
        for (near, far, place) in self.fringe {
            let lod = world.spawn_lod_prepared(vec![(near, 50.), (far, 260.)])?;
            world.set_lod_places(lod, &[place])?;
        }
        if let Some(ornaments) = self.ornaments {
            ornaments.spawn(world)?;
        }
        if let Some(garden) = self.garden {
            garden.spawn(world)?;
        }
        Ok(())
    }
}

fn stone_grey() -> Color {
    rgb(214, 205, 188)
}
fn iron() -> Color {
    rgb(58, 54, 50)
}
fn rust() -> Color {
    rgb(104, 62, 38)
}
fn oak() -> Color {
    rgb(84, 60, 41)
}

struct Builder {
    site: Site,
    out: Stone,
    layer: TextureLayer,
    cut: Masonry,
    seed: u32,
    /// Fallen blocks at the feet of the walls, dressed in the wall's stone.
    rubble: Mesh,
    /// Ivy up the garden walls' faces and the ruins.
    ivy: IvyGrowth,
    /// Picks for the rubble and the ivy, the same on every machine.
    rng: engine::rng::SplitMix64,
    /// Small stone, wood and cloth in the estate frame (ground = gate).
    trim: Mesh,
    iron: Mesh,
    bronze: Mesh,
}

impl Builder {
    /// One structural part: the same pose for its blocks, solids and opening.
    fn mount(&mut self, part: Architecture, pose: Place, growth: Growth) -> EngineResult<()> {
        let transform = pose.to_matrix();
        for &(mut b, half) in part.solids() {
            b.position = transform.transform_point3(b.position);
            b.yaw_degrees += pose.yaw_degrees;
            let roundoff = b.position.abs().max_element() * f32::EPSILON;
            self.out.solids.push((b, half + Vec3::splat(roundoff)));
        }
        let mut mesh = part.into_mesh();
        let mut pose = pose;
        pose.tint = rgb(226, 226, 220);
        self.layer.apply_scaled(&mut mesh, 1.4)?;
        mesh.set_growth(growth)?;
        self.out.pieces.push((mesh.prepare(), pose));
        self.seed += 1;
        Ok(())
    }

    /// A wall from `h` up, centred on (u, v), `size` = length, height,
    /// thickness; yaw 90 runs it along v. `ruin` breaks its top.
    fn wall(
        &mut self,
        [u, h, v]: [f32; 3],
        size: [f32; 3],
        yaw: f32,
        ruin: f32,
    ) -> EngineResult<()> {
        let cut = Masonry {
            ruin,
            missing: self.cut.missing + ruin * 0.05,
            ..self.cut.clone()
        };
        // Long, standing panels gather ivy and drop blocks at their feet.
        if size[0] >= 2.5 && size[1] >= 1.5 {
            let along = Vec2::from_angle(-yaw.to_radians()) * size[0] * 0.5;
            let mid = Vec2::new(u, v);
            self.overgrow(mid - along, mid + along, size[1] - 0.5, size[2], ruin)?;
        }
        let part = Architecture::slab(size.into(), &cut, self.seed)?;
        let growth = Growth {
            moss: 0.18 + ruin * 0.3,
            lichen: 0.05,
            stains: 0.3,
        };
        self.mount(part, self.site.place(u, h, v, yaw), growth)
    }

    /// A run of wall between two points along one axis, in panels with
    /// piers, sunk into the ground by its footing. Heights from the ground
    /// under each panel's middle.
    fn run(
        &mut self,
        from: [f32; 2],
        to: [f32; 2],
        height: f32,
        thick: f32,
        ruin: f32,
    ) -> EngineResult<()> {
        let (a, b) = (Vec2::from(from), Vec2::from(to));
        let len = a.distance(b);
        let yaw = if (b - a).x.abs() > (b - a).y.abs() {
            0.
        } else {
            90.
        };
        let n = (len / 9.).ceil().max(1.) as usize;
        for i in 0..n {
            let t0 = i as f32 / n as f32;
            let t1 = (i + 1) as f32 / n as f32;
            let mid = a.lerp(b, (t0 + t1) * 0.5);
            let ground = self.site.level(mid.x, mid.y);
            let seg = len / n as f32;
            self.wall(
                [mid.x, ground - 0.5, mid.y],
                [seg, height + 0.5, thick],
                yaw,
                ruin,
            )?;
            if i > 0 {
                let p = a.lerp(b, t0);
                let g = self.site.level(p.x, p.y);
                self.wall(
                    [p.x, g - 0.5, p.y],
                    [thick + 0.5, height + 0.9, thick + 0.5],
                    yaw,
                    ruin * 0.5,
                )?;
            }
        }
        Ok(())
    }

    /// Ivy up one or both faces of a wall panel from `a` to `b`, and the
    /// blocks fallen from its top lying at its feet (more where it is more
    /// ruined). Local metres, the ground from the terraces.
    fn overgrow(
        &mut self,
        a: Vec2,
        b: Vec2,
        height: f32,
        thick: f32,
        ruin: f32,
    ) -> EngineResult<()> {
        let along = (b - a).normalize_or_zero();
        let out = Vec2::new(along.y, -along.x);
        let len = a.distance(b);
        let lift = |p: Vec2, s: &Self| Vec3::new(p.x, s.site.level(p.x, p.y), p.y);
        for side in [1f32, -1.] {
            if self.rng.unit() < 0.55 {
                let width = self.rng.range(1.6, (len * 0.6).max(1.7));
                let at = a + along
                    * self
                        .rng
                        .range(width * 0.5, (len - width * 0.5).max(width * 0.5));
                let foot = lift(at + out * side * (thick * 0.5 + 0.02), self);
                let up = height * self.rng.range(0.45, 1.0);
                let flat = |d: Vec2| Vec3::new(d.x, 0., d.y);
                self.ivy
                    .climb(foot, flat(along), flat(out * side), width, up);
            }
        }
        let fallen = (ruin * 9.) as usize + usize::from(self.rng.unit() < 0.4);
        for _ in 0..fallen {
            let side = if self.rng.unit() < 0.5 { 1. } else { -1. };
            let p = a
                + along * self.rng.range(0., len)
                + out * side * (thick * 0.5 + self.rng.range(0.15, 1.6));
            let size = Vec3::new(
                self.rng.range(0.32, 0.6),
                self.rng.range(0.2, 0.32),
                self.rng.range(0.3, 0.5),
            );
            self.fallen_block(p, size)?;
        }
        Ok(())
    }

    /// The scattered limestone is low enough to step over. Embed its
    /// lower edge in the terrace even when the block has tipped.
    fn fallen_block(&mut self, p: Vec2, size: Vec3) -> EngineResult<()> {
        let yaw = self.rng.range(0., std::f32::consts::TAU);
        let up = Vec3::new(self.rng.range(-0.35, 0.35), 1., self.rng.range(-0.3, 0.3)).normalize();
        let along = Vec3::new(yaw.cos(), 0., yaw.sin());
        let forward = along.cross(up).normalize();
        let across = up.cross(forward);
        let half = size * 0.5;
        let extent = Vec3::new(across.y, up.y, forward.y).abs().dot(half);
        let y = self.site.level(p.x, p.y) + (0.35 - extent).min(half.y * 0.65);
        crate::dungeon::add_turned_box(
            &mut self.rubble,
            Vec3::new(p.x, y, p.y),
            [across, up, forward],
            half,
            rgb(255, 255, 255),
        )
    }

    fn build(&mut self) -> EngineResult<()> {
        self.garden_wall()?;
        self.gate()?;
        self.terrace()?;
        self.kitchen_garden()?;
        self.rags()?;
        self.fountain()?;
        self.servants()?;
        self.east_wing()?;
        self.bellcote()?;
        self.orangery()?;
        self.house_front()?;
        let pose = self.site.place(0., 0., 0., 0.);
        let mut rubble = std::mem::take(&mut self.rubble);
        if rubble.point_count() > 0 {
            self.layer.apply_scaled(&mut rubble, 1.4)?;
            rubble.set_growth(Growth {
                moss: 0.45,
                lichen: 0.08,
                stains: 0.3,
            })?;
            let mut p = pose;
            p.tint = rgb(204, 206, 200);
            self.out.pieces.push((rubble.prepare(), p));
        }
        let ivy = std::mem::replace(&mut self.ivy, IvyGrowth::new(Ivy::default(), 0)).build()?;
        self.out
            .fringe
            .push((ivy.near.prepare(), ivy.far.prepare(), pose));
        self.iron.set_surface_material(SurfaceMaterial {
            roughness: 0.72,
            metallic: 0.35,
            ..SurfaceMaterial::METAL
        });
        self.bronze.set_surface_material(SurfaceMaterial {
            roughness: 0.5,
            metallic: 0.6,
            ..SurfaceMaterial::METAL
        });
        for mesh in [
            std::mem::take(&mut self.trim),
            std::mem::take(&mut self.iron),
            std::mem::take(&mut self.bronze),
        ] {
            if mesh.point_count() > 0 {
                self.out.pieces.push((mesh.prepare(), pose));
            }
        }
        Ok(())
    }

    /// The long garden wall: lower towards the causeway, ruined along the
    /// back above the mere. The gate breaks the front.
    fn garden_wall(&mut self) -> EngineResult<()> {
        let (u, back) = (HALF_U - 0.4, DEPTH - 0.4);
        self.run([-u, 0.4], [-4.9, 0.4], 3.1, 0.8, 0.12)?;
        self.run([4.9, 0.4], [u, 0.4], 3.1, 0.8, 0.12)?;
        for s in [-1., 1.] {
            self.run([s * u, 0.4], [s * u, STEP_V], 3.1, 0.8, 0.2)?;
            self.run([s * u, STEP_V], [s * u, back], 3.1, 0.8, 0.3)?;
        }
        self.run([-u, back], [u, back], 2.4, 0.8, 0.45)
    }

    /// Stone piers with urns, one iron leaf hanging open on its pintles
    /// and one fallen in the grass.
    fn gate(&mut self) -> EngineResult<()> {
        for s in [-1., 1.] {
            let u = s * 4.2;
            self.wall([u, -0.5, 0.4], [1.5, 5.1, 1.5], 0., 0.)?;
            self.wall([u, 4.6, 0.4], [1.9, 0.35, 1.9], 0., 0.)?;
            // The urn on the cap is a prop (ornaments.rs).
        }
        // Open leaf: hinged on the west pier, swung in and sagging.
        let hinge = Vec3::new(3.4, 0.15, 0.6);
        let dir = Vec3::new(-0.35, -0.02, 0.94).normalize();
        self.leaf(hinge, dir, 3.3, 0.)?;
        for y in [0.35, 2.75] {
            let pintle = hinge + Vec3::Y * y;
            beam(
                &mut self.iron,
                pintle,
                pintle + Vec3::X * 0.15,
                0.05,
                iron(),
            )?;
        }
        // Fallen leaf, flat in the grass inside the east pier.
        let foot = Vec3::new(-6.2, 0.08, 2.6);
        for i in 0..12 {
            let x = foot + Vec3::new(i as f32 * 0.29, 0., i as f32 * 0.02);
            beam(
                &mut self.iron,
                x,
                x + Vec3::new(0.05, 0.04, 3.1),
                0.035,
                rust(),
            )?;
        }
        for t in [0.25, 1.6, 2.9] {
            beam(
                &mut self.iron,
                foot + Vec3::new(0., 0.05, t),
                foot + Vec3::new(3.25, 0.06, t + 0.24),
                0.05,
                iron(),
            )?;
        }
        Ok(())
    }

    fn leaf(&mut self, hinge: Vec3, dir: Vec3, width: f32, _: f32) -> EngineResult<()> {
        for i in 0..12 {
            let foot = hinge + dir * (0.1 + i as f32 * width / 12.);
            let h = 3.1 + 0.25 * ((i as f32 * 0.52).sin());
            beam(&mut self.iron, foot, foot + Vec3::Y * h, 0.035, iron())?;
            // Spear tips.
            beam(
                &mut self.iron,
                foot + Vec3::Y * h,
                foot + Vec3::Y * (h + 0.22),
                0.018,
                rust(),
            )?;
        }
        for y in [0.35, 1.5, 2.75] {
            beam(
                &mut self.iron,
                hinge + Vec3::Y * y,
                hinge + dir * width + Vec3::Y * (y - 0.18),
                0.055,
                iron(),
            )?;
        }
        Ok(())
    }

    /// The retaining wall between the terraces, its parapet and the stair.
    fn terrace(&mut self) -> EngineResult<()> {
        let mid = (STEP_V + TOP_V) * 0.5;
        let deep = TOP_V - STEP_V;
        let inner = HALF_U - 0.8;
        for s in [-1., 1.] {
            let (a, b) = (s * 4.4, s * inner);
            let len = (b - a).abs();
            let centre = (a + b) * 0.5;
            // The terrace's front: a wall from the lower ground to a coping.
            let n = (len / 9.).ceil() as usize;
            for i in 0..n {
                let u = a + (b - a) * (i as f32 + 0.5) / n as f32;
                self.wall([u, -0.6, mid], [len / n as f32, RISE + 0.6, deep], 0., 0.)?;
            }
            // A balustrade-height parapet along the top, broken in places.
            for i in 0..n {
                if i % 4 == 3 {
                    continue;
                }
                let u = a + (b - a) * (i as f32 + 0.5) / n as f32;
                self.wall(
                    [u, RISE, STEP_V + 0.35],
                    [len / n as f32, 0.85, 0.5],
                    0.,
                    0.35,
                )?;
            }
            let _ = centre;
            self.wall(
                [s * 4.2, -0.6, STEP_V + 0.2],
                [1.1, RISE + 1.9, 1.1],
                0.,
                0.,
            )?;
            let top = Vec3::new(s * 4.2, RISE + 1.3, STEP_V + 0.2);
            self.trim.append_translated(
                &Mesh::cylinder(Vec3::ZERO, Vec3::Y, 0.34, 0.6, 12, stone_grey())?,
                top + Vec3::Y * 0.3,
            )?;
        }
        let stair = Architecture::stair(7.6, RISE, deep, 10, &self.cut, self.seed)?;
        self.mount(
            stair,
            self.site.place(0., 0., STEP_V, 0.),
            Growth {
                moss: 0.3,
                lichen: 0.05,
                stains: 0.3,
            },
        )
    }

    /// Low walls round the kitchen garden, open to the drive.
    fn kitchen_garden(&mut self) -> EngineResult<()> {
        let ([u0, u1], [v0, v1]) = KITCHEN_GARDEN;
        self.run([u0, v0], [u1, v0], 1.7, 0.55, 0.3)?;
        self.run([u0, v1], [u1, v1], 1.7, 0.55, 0.3)?;
        self.run([u0, v0], [u0, v1], 1.7, 0.55, 0.3)?;
        let gap = (v0 + v1) * 0.5;
        self.run([u1, v0], [u1, gap - 2.2], 1.7, 0.55, 0.3)?;
        self.run([u1, gap + 2.2], [u1, v1], 1.7, 0.55, 0.3)?;
        // Raised beds gone to seed.
        for i in 0..4 {
            let v = v0 + 6. + i as f32 * 9.;
            for (u, w) in [(u0 + 8., 9.), (u0 + 22., 9.)] {
                self.trim
                    .add_box([u, 0.15, v], [w, 0.3, 3.2], rgb(92, 70, 52))?;
            }
        }
        Ok(())
    }

    /// The bandits' line: red rags on posts along the foot of the terrace.
    /// They never go past it.
    fn rags(&mut self) -> EngineResult<()> {
        for i in 0..9 {
            let u = 9. + i as f32 * 7. + (i as f32 * 1.7).sin();
            let v = STEP_V - 2.2 + (i as f32 * 2.3).cos() * 0.6;
            let foot = Vec3::new(u, -0.3, v);
            let lean = Vec3::new(0.08 * (i as f32).sin(), 2.2, 0.06);
            beam(&mut self.trim, foot, foot + lean, 0.07, oak())?;
            let top = foot + lean * 0.9;
            let knot = top - Vec3::Z * 0.045;
            beam(
                &mut self.trim,
                top - Vec3::Y * 0.06,
                top + Vec3::Y * 0.06,
                0.11,
                rgb(122, 28, 22),
            )?;
            let gust = (i as f32 * 2.4).sin();
            self.out.ties.pin(
                self.site
                    .place(knot.x, knot.y, knot.z, -65. + 10. * gust)
                    .with_scale(0.61 + 0.08 * gust),
            );
        }
        Ok(())
    }

    /// The dry fountain and the bronze Lady at the hub of the upper terrace.
    /// The fountain itself is a prop (ornaments.rs); here only what stops
    /// a walker at its basin.
    fn fountain(&mut self) -> EngineResult<()> {
        let [u, v] = FOUNTAIN;
        let at = self.site.point(u, RISE + 1.1, v);
        self.out.solids.push((
            Place::new(at.x, at.y, at.z).with_yaw_deg(self.site.yaw()),
            Vec3::new(4.2, 1.1, 4.2),
        ));
        Ok(())
    }

    /// The servants' range: two storeys of rubble walls, roof and floors
    /// gone, doors and windows open to the court.
    fn servants(&mut self) -> EngineResult<()> {
        let ([u0, u1], [v0, v1]) = SERVANTS;
        let h = 6.8;
        let base = RISE - 0.5;
        // Long walls: ground floor with two doorways, upper floor windows.
        for v in [v0, v1] {
            let mut u = u0;
            let doors = [-59., -45.];
            while u < u1 - 0.01 {
                let next = (u + 4.).min(u1);
                let mid = (u + next) * 0.5;
                let door = doors.iter().any(|d| (mid - d).abs() < 1.9) && v == v0;
                let lower = if door { 0. } else { 3.9 };
                if lower > 0. {
                    self.wall([mid, base, v], [next - u, lower + 0.5, 0.7], 0., 0.)?;
                } else {
                    self.wall([mid, base + 3.2, v], [next - u, 0.7 + 0.5, 0.7], 0., 0.)?;
                    for s in [-1., 1.] {
                        self.wall([mid + s * 1.55, base, v], [0.9, 3.2, 0.7], 0., 0.)?;
                    }
                }
                // Upper floor: a window in each bay.
                let top = h - 3.9 - ((mid * 0.7).sin() * 1.2).max(-0.6);
                for s in [-1., 1.] {
                    self.wall([mid + s * 1.4, base + 4.4, v], [1.2, top, 0.7], 0., 0.6)?;
                }
                self.wall([mid, base + 4.4, v], [1.6, 0.9, 0.7], 0., 0.4)?;
                u = next;
            }
        }
        for u in [u0, u1] {
            let tall = if u == u1 { h } else { h - 1.8 };
            self.wall(
                [u, base, (v0 + v1) * 0.5],
                [v1 - v0 - 0.7, tall + 0.5, 0.7],
                90.,
                0.7,
            )?;
        }
        self.range_rooms()?;
        // Charred joist ends still in their pockets.
        for i in 0..7 {
            let u = u0 + 2. + i as f32 * 3.9;
            if i % 3 == 1 {
                continue;
            }
            let a = Vec3::new(u, RISE + 3.7, v0 + 0.2);
            let b = a + Vec3::new(0.3 * (i as f32).sin(), -0.4 - 0.3 * (i % 2) as f32, 3.1);
            beam(&mut self.trim, a, b, 0.13, rgb(46, 38, 32))?;
        }
        Ok(())
    }

    /// The east wing: three storeys of wall where it meets the house,
    /// falling away to a stump at the east end; the floors snapped off.
    fn east_wing(&mut self) -> EngineResult<()> {
        let ([u0, u1], [v0, v1]) = EAST_WING;
        let base = RISE - 0.5;
        let heights = [4.2, 5.6, 7.4, 9.2, 10.6, 11.6];
        for v in [v0, v1] {
            for (i, top) in heights.iter().enumerate() {
                let a = u0 + (u1 - u0) * i as f32 / 6.;
                let b = u0 + (u1 - u0) * (i + 1) as f32 / 6.;
                let mid = (a + b) * 0.5;
                // Window bays: a pier either side and a sill below.
                self.wall([mid, base, v], [b - a, 1.6, 0.9], 0., 0.)?;
                for s in [-1., 1.] {
                    self.wall(
                        [mid + s * 1.35, base + 1.6, v],
                        [1.3, top - 1.1, 0.9],
                        0.,
                        0.75,
                    )?;
                }
                if *top > 6. {
                    self.wall([mid, base + 3.9, v], [1.4, 1.8, 0.9], 0., 0.2)?;
                }
                if *top > 9.5 {
                    self.wall([mid, base + 7.6, v], [1.4, 1.2, 0.9], 0., 0.5)?;
                }
            }
        }
        // The east end: a stump of wall and the fall.
        self.wall(
            [u0, base, (v0 + v1) * 0.5],
            [v1 - v0 - 0.9, 3., 0.9],
            90.,
            0.9,
        )?;
        // Floors: the first reaches half way, the second a few metres.
        for (h, from) in [(3.75, -18.), (7.55, -11.)] {
            let len = u1 - from;
            self.wall(
                [(from + u1) * 0.5, RISE + h, (v0 + v1) * 0.5],
                [len, 0.32, v1 - v0 - 1.8],
                0.,
                0.,
            )?;
            // Splintered boards past the snapped edge.
            for i in 0..9 {
                let v = v0 + 1.6 + i as f32 * (v1 - v0 - 3.2) / 8.;
                let reach = 0.6 + 1.1 * ((i as f32 * 1.9 + h).sin() * 0.5 + 0.5);
                let a = Vec3::new(from, RISE + h + 0.17, v);
                beam(
                    &mut self.trim,
                    a,
                    a + Vec3::new(-reach, -0.25 * reach, 0.05),
                    0.09,
                    oak(),
                )?;
            }
        }
        // Rubble where the rest came down.
        for _ in 0..70 {
            let at = Vec2::new(
                self.rng.range(u0 - 4., u0 + 14.),
                self.rng.range(v0 - 2., v1 + 2.),
            );
            let size = Vec3::new(
                self.rng.range(0.35, 0.96),
                self.rng.range(0.19, 0.42),
                self.rng.range(0.30, 0.67),
            );
            self.fallen_block(at, size)?;
        }
        Ok(())
    }

    /// Keep a clear view of the entrance across the court. The rest of
    /// the facade is slowly disappearing into the garden.
    fn house_front(&mut self) -> EngineResult<()> {
        let [u, centre] = HOUSE.at;
        let v = centre - HOUSE.hv;
        for side in [-1., 1.] {
            let at = u + side * 1.32;
            for (base, w, h, depth) in [
                (-0.08, 0.81, 0.48, 0.85),
                (0.4, 0.56, 2.98, 0.62),
                (3.38, 0.76, 0.24, 0.8),
            ] {
                self.wall([at, RISE + base, v - 0.18], [w, h, depth], 0., 0.)?;
            }
        }
        self.wall([u, RISE + 3.62, v - 0.24], [3.7, 0.36, 0.92], 0., 0.)?;
        self.wall([u, RISE + 3.98, v - 0.23], [4.1, 0.19, 1.12], 0., 0.)?;
        // Broad shallow flags, with a few missing from the outer edges.
        for row in 0..10 {
            for col in -2..=2 {
                if matches!((row, col), (3, 2) | (6, -2) | (8, 2) | (9, -2)) {
                    continue;
                }
                let h = if row < 2 { 0.11 } else { 0.04 };
                self.rubble.add_box(
                    [
                        u + col as f32 * 0.78,
                        RISE + h - 0.10,
                        v - 0.32 - row as f32 * 0.62,
                    ],
                    [0.765, 0.2, 0.61],
                    rgb(208, 208, 200),
                )?;
            }
        }
        for (x, width, height) in [
            (-18., 5., 10.1),
            (-12., 3., 5.2),
            (-3.7, 2.2, 3.7),
            (7., 4.1, 7.3),
            (18.6, 5., 11.6),
        ] {
            self.ivy.climb(
                Vec3::new(u + x, RISE, v - 0.045),
                Vec3::X,
                -Vec3::Z,
                width,
                height,
            );
        }
        Ok(())
    }

    /// The empty bellcote straddles the chapel eaves. Its bell lies below.
    fn bellcote(&mut self) -> EngineResult<()> {
        let ([u0, u1], [v0, _]) = CHAPEL.extent();
        let u = (u0 + u1) * 0.5;
        let base = RISE + 6.32;
        for side in [-1., 1.] {
            self.wall(
                [u + side * 0.86, base, v0 + 0.33],
                [0.45, 3.6, 0.76],
                0.,
                0.,
            )?;
        }
        self.wall([u, base + 3.6, v0 + 0.33], [2.4, 0.46, 1.0], 0., 0.)?;
        self.wall([u, base + 4.06, v0 + 0.33], [1.64, 0.34, 0.84], 0., 0.15)?;
        let bell = Vec3::new(u + 4.5, RISE + 0.55, v0 - 1.5);
        let bronze = rgb(98, 92, 64);
        // On its side, mouth to the chapel door.
        for (i, (r, w)) in [(0.6, 0.25), (0.52, 0.3), (0.42, 0.3), (0.32, 0.2)]
            .iter()
            .enumerate()
        {
            self.bronze.append_translated(
                &Mesh::cylinder(Vec3::ZERO, Vec3::Z, *r, *w, 18, bronze)?,
                bell + Vec3::Z * (i as f32 * 0.26),
            )?;
        }
        let at = self.site.point(bell.x, RISE + 0.5, bell.z + 0.4);
        self.out.solids.push((
            Place::new(at.x, at.y, at.z).with_yaw_deg(self.site.yaw()),
            Vec3::new(0.6, 0.5, 0.6),
        ));
        Ok(())
    }

    /// The orangery's drum wall as solids: the model itself (AssetGenerator
    /// prop_thornwall_orangery) is placed with the ornaments. The wall
    /// stands 2.6 m to the arches; the door bay is left open.
    fn orangery(&mut self) -> EngineResult<()> {
        let ([cu, cv], _) = ORANGERY;
        let centre = self.site.place(cu, RISE, cv, ORANGERY_DOOR_YAW);
        let to_world = centre.to_matrix();
        let (n, r) = (32, 7.6f32);
        for i in 0..n {
            let a = (i as f32 + 0.5) / n as f32 * 360.;
            if a < 12. || a > 348. {
                continue; // the door, on the model's +Z side
            }
            let local = Vec3::new(r * a.to_radians().sin(), 1.3, r * a.to_radians().cos());
            let at = to_world.transform_point3(local);
            let half = r * std::f32::consts::PI / n as f32 + 0.1;
            self.out.solids.push((
                Place::new(at.x, at.y, at.z).with_yaw_deg(self.site.yaw() + ORANGERY_DOOR_YAW + a),
                Vec3::new(half, 1.3, 0.45),
            ));
        }
        Ok(())
    }
}
