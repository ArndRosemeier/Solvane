use super::*;
pub(super) mod hall;
pub(super) mod library;
use crate::towns::landmarks::beam;

const IRON: [u8; 3] = [69, 65, 58];
fn iron() -> Color {
    rgb(IRON[0], IRON[1], IRON[2])
}

// Mutate only via Builder::court. A structural piece registers both its
// visible mesh and the same Engine solids used by the host and player.
pub(super) struct Builder {
    origin: Vec3,
    pub(super) pieces: Vec<(PreparedMesh, Place)>,
    pub(super) solids: Vec<(Place, Vec3)>,
    pub(super) openings: Vec<[Vec3; 4]>,
    pub(super) fittings: Mesh,
    pub(super) banquet_detail: Mesh,
    pub(super) library_detail: Mesh,
    pub(super) library_door: Option<[Vec3; 4]>,
    pub(super) fires: Vec<(Vec3, bool)>,
    pub(super) stair_doors: Vec<[Vec3; 4]>,
    detail: Mesh,
    stone: TextureLayer,
    cut: Masonry,
    seed: u32,
}

impl Builder {
    pub(super) fn new(origin: Vec3) -> EngineResult<Self> {
        Ok(Self {
            stone: crate::material_assets::layer(
                crate::land::textures_dir().join("concord_face"),
                1.4,
            )?,
            origin,
            pieces: vec![],
            solids: vec![],
            openings: vec![],
            fittings: Mesh::new(),
            banquet_detail: Mesh::new(),
            library_detail: Mesh::new(),
            library_door: None,
            fires: vec![],
            stair_doors: vec![],
            detail: Mesh::new(),
            cut: Masonry {
                course: [0.37, 0.54],
                block: [0.64, 1.18],
                depth: 0.16,
                chipped: 0.48,
                variation: 0.34,
                ..Default::default()
            },
            seed: 781,
        })
    }

    fn set(&mut self, part: Architecture, p: Vec3, yaw: f32, passage: bool) -> EngineResult<()> {
        let q = self.origin + p;
        let mut pose = Place::new(q.x, q.y, q.z).with_yaw_deg(yaw);
        pose.tint = rgb(182, 190, 198);
        let transform = pose.to_matrix();
        for &(mut local, half) in part.solids() {
            local.position = transform.transform_point3(local.position);
            local.yaw_degrees += yaw;
            // Translating the two halves of an arch to kilometre-scale
            // coordinates rounds opposite centres outwards. Include one
            // world-space float of error so a vertical ray cannot slip
            // through the crown. This applies to sight and physics alike.
            let roundoff = local.position.abs().max_element() * f32::EPSILON;
            self.solids.push((local, half + Vec3::splat(roundoff)));
        }
        if passage {
            self.openings.push(
                part.opening()
                    .expect("gate arch")
                    .map(|v| transform.transform_point3(v)),
            );
        }
        let mut mesh = part.into_mesh();
        self.stone.apply_scaled(&mut mesh, 1.4)?;
        mesh.set_growth(Growth {
            moss: 0.36,
            lichen: 0.27,
            stains: 0.49,
        })?;
        self.pieces.push((mesh.prepare(), pose));
        self.seed += 1;
        Ok(())
    }

    fn wall(&mut self, p: [f32; 3], size: [f32; 3]) -> EngineResult<()> {
        self.set(
            Architecture::slab(size.into(), &self.cut, self.seed)?,
            p.into(),
            0.,
            false,
        )?;
        Ok(())
    }

    pub(super) fn court(&mut self) -> EngineResult<()> {
        // The two arches and the vault share their clear envelope.
        let rise = 3.1;
        for z in [ENTRY.z, ENTRY.z + PASSAGE] {
            self.set(
                Architecture::pointed(
                    Vec3::new(8., 7.4, 1.),
                    SPAN,
                    SPRING,
                    rise,
                    &self.cut,
                    self.seed,
                )?,
                Vec3::new(0., 0., z),
                0.,
                true,
            )?;
        }
        self.set(
            Architecture::vault(SPAN, rise, PASSAGE - 1., 0.55, &self.cut, self.seed)?,
            ENTRY + Vec3::new(0., SPRING, PASSAGE * 0.5),
            0.,
            false,
        )?;
        for sign in [-1., 1.] {
            self.wall([sign * 3., -0.65, -7.5], [2., 3.65, 4.])?;
            self.wall([sign * 3.5, 3., -7.5], [1., 4.4, 4.])?;
            self.wall([sign * 3.65, -0.6, -10.65], [1.25, 9.25, 1.25])?;
            self.wall([sign * 3.65, 8.65, -10.65], [1.5, 0.4, 1.5])?;
            self.spire(Vec3::new(sign * 3.65, 9.05, -10.65), 0.7, 2.1)?;
            // Iron runners in the vaulted passage.
            for z in [-9.3, -5.7] {
                self.fittings
                    .add_box([sign * 1.98, 1.5, z], [0.09, 3., 0.15], iron())?;
            }
            self.brazier(Vec3::new(sign * 4.8, 0., -13.))?;
            self.wall([sign * 19., -1.6, 4.05], [1.25, 6.8, 28.9])?;
            for z in [-9., 1., 11., 18.] {
                self.wall([sign * 19., -1.5, z], [2., 7.8, 2.])?;
            }
            for i in 0..14 {
                if (i == 3 || i == 4) && sign < 0. {
                    continue;
                }
                self.wall([sign * 19., 5.2, -8. + i as f32 * 2.], [1.15, 0.88, 1.])?;
            }
        }
        // The west postern is the way in before the bars are raised.
        self.wall([11.5, -0.8, -10.], [15., 6.1, 1.])?;
        self.wall([-6.5, -0.7, -10.], [5., 5.6, 1.])?;
        self.wall([-17., -0.9, -10.], [4., 5.8, 1.])?;
        self.set(
            Architecture::pointed(Vec3::new(6., 4.9, 1.), 3., 2.38, 1.97, &self.cut, self.seed)?,
            Vec3::new(-12., 0., -10.),
            0.,
            false,
        )?;
        for i in -9i32..=9 {
            let x = i as f32 * 2.;
            let h = if i.abs() < 2 {
                7.4
            } else if i > 0 {
                5.3
            } else {
                4.9
            };
            if i != 6 && i != 7 {
                self.wall([x, h, -10.], [1., 0.92, 0.94])?;
            }
        }
        // The openings, leaves and Host reach checks use the same portal bounds.
        let mut left = -19.;
        for p in [access::LOW, access::HIGH] {
            let end = p.at.x - p.width * 0.5;
            self.wall([(left + end) * 0.5, -1.8, p.at.z], [end - left, 10.6, 1.3])?;
            let lintel = p.at.y + p.height;
            self.wall([p.at.x, lintel, p.at.z], [p.width, 8.8 - lintel, 1.3])?;
            if p.at.y > 0. {
                self.wall([p.at.x, -1.8, p.at.z], [p.width, 1.8 + p.at.y, 1.3])?;
            }
            left = end + p.width;
        }
        self.wall([(left + 19.) * 0.5, -1.8, 18.], [19. - left, 10.6, 1.3])?;
        // The hall's walls hide the ends of its floor.
        self.wall([0., -2., 29.825], [23.9, 2.04, 22.35])?;
        self.detail.add_box(
            access::HANDLE + Vec3::new(0., 1.25, -0.13),
            [0.52, 0.76, 0.23],
            iron(),
        )?;
        for c in [access::KEY, access::CHEST] {
            let at = self.origin + c;
            self.solids.push((
                Place::new(at.x, at.y + 0.29, at.z),
                Vec3::new(0.47, 0.29, 0.30),
            ));
        }
        for x in [-9., 0., 9.] {
            self.wall([x, -1., 17.3], [1.65, 9., 1.5])?;
        }
        // A lintel hides the hoist behind the bars above head height.
        self.detail
            .add_box([0., 3.35, ENTRY.z + 0.23], [4.2, 0.32, 0.26], iron())?;
        // Brackets project the flame away from the face of the wall.
        for (wall, dir) in [
            (Vec3::new(-9.9, 2.45, -10.5), -1.),
            (Vec3::new(3.43, 2.45, -4.5), 1.),
            (Vec3::new(13.45, 4.45, 17.35), -1.),
        ] {
            let bowl = wall + Vec3::Z * (dir * 0.58);
            beam(&mut self.detail, wall - Vec3::Y * 0.52, bowl, 0.11, iron())?;
            self.detail.add_box(bowl, [0.5, 0.19, 0.48], iron())?;
            self.fires
                .push((self.origin + bowl + Vec3::Y * 0.09, false));
        }
        self.tower()?;
        self.stables()?;
        self.undercroft()?;
        self.banquet()?;
        self.library()?;
        self.detail.add_box(
            LEVER + Vec3::new(0., 1.25, -0.14),
            [0.52, 0.76, 0.23],
            iron(),
        )?;
        let detail = std::mem::replace(&mut self.detail, Mesh::new());
        self.pieces.push((
            detail.prepare(),
            Place::new(self.origin.x, self.origin.y, self.origin.z),
        ));
        Ok(())
    }

    fn undercroft(&mut self) -> EngineResult<()> {
        use crypt::{BALCONY, CELL, COURT, DEPTH, EAST, LANDING};
        let x = EAST.foot.x;
        for f in [COURT, EAST] {
            self.set(
                Architecture::stair(f.width, f.rise, f.run(), f.steps(), &self.cut, self.seed)?,
                f.foot,
                0.,
                false,
            )?;
        }
        self.wall([11.25, -1.5, LANDING + 1.3], [12.5, BALCONY + 1.5, 2.6])?;
        // Return flight under the east roof. Deep foundations seal the open
        // excavation against the courtyard and carry the north curtain wall.
        for sign in [-1., 1.] {
            self.wall([x + sign * 2.6, -11.5, 2.6], [1., 16.6, 23.8])?;
            self.wall([x + sign * 2.6, 5.1, 2.6], [1.2, 0.28, 23.8])?;
            for z in [-6., 0., 6., 12.] {
                self.wall([x + sign * 2.75, -1.25, z], [1.45, 7., 0.93])?;
            }
        }
        self.set(
            Architecture::vault(4.2, 2.3, 23.5, 0.44, &self.cut, self.seed)?,
            Vec3::new(x, 5.1, 2.25),
            0.,
            false,
        )?;
        let start = self.openings.len();
        self.set(
            Architecture::pointed(
                Vec3::new(6.2, 5.3, 0.9),
                3.7,
                2.7,
                2.13,
                &self.cut,
                self.seed,
            )?,
            Vec3::new(x, BALCONY, 14.35),
            0.,
            true,
        )?;
        self.wall([x, -5.7, -8.6], [5., 13.3, 1.3])?;
        // The last arch rises from the rock at the foot of the stairs.
        self.set(
            Architecture::pointed(
                Vec3::new(5.3, 5.25, 0.8),
                3.65,
                2.6,
                2.,
                &self.cut,
                self.seed,
            )?,
            Vec3::new(x, -10.85, -7.95),
            0.,
            true,
        )?;
        self.stair_doors = self.openings.split_off(start);
        for (z, sign) in [(11., -1.), (4., 1.), (-3., -1.)] {
            let y = EAST.foot.y + EAST.rise * (z - EAST.foot.z) / EAST.run();
            let bowl = Vec3::new(x + sign * 1.72, y + 2., z);
            beam(
                &mut self.detail,
                bowl + Vec3::new(sign * 0.52, -0.52, 0.),
                bowl,
                0.11,
                iron(),
            )?;
            self.detail.add_box(bowl, [0.44, 0.19, 0.44], iron())?;
            self.fires
                .push((self.origin + bowl + Vec3::Y * 0.11, false));
        }

        // A dry vigil hall, aligned on the passage to the Ossuary.
        // Narrow transverse ribs leave a clear processional aisle and side aisles.
        for z in [CELL, CELL + 4.] {
            self.set(
                Architecture::pointed(
                    Vec3::new(6.5, 6.65, 0.75),
                    4.4,
                    3.05,
                    2.95,
                    &self.cut,
                    self.seed,
                )?,
                Vec3::new(x, DEPTH - 0.42, z),
                0.,
                false,
            )?;
            for sign in [-1., 1.] {
                for y in [0., 2.55] {
                    self.wall([x + sign * 2.72, DEPTH + y - 0.14, z], [1.29, 0.37, 1.2])?;
                }
            }
        }
        self.set(
            Architecture::vault(4.4, 3., 8., 0.36, &self.cut, self.seed)?,
            Vec3::new(x, DEPTH + 2.7, CELL),
            0.,
            false,
        )?;
        Ok(())
    }

    fn spire(&mut self, foot: Vec3, r: f32, h: f32) -> EngineResult<()> {
        let tip = foot + Vec3::Y * h;
        // Taper the roof to the finial using eight triangular faces.
        for i in 0..8 {
            let rim = |k: f32| {
                let a = k * std::f32::consts::FRAC_PI_4;
                foot + Vec3::new(a.cos(), 0., a.sin()) * r
            };
            let mut ids = Vec::new();
            for p in [rim(i as f32), tip, rim(i as f32 + 1.)] {
                let id = self.detail.add_point(p)?;
                self.detail.set_point_color(id, rgb(59, 67, 81))?;
                ids.push(id);
            }
            self.detail.add_face(&ids)?;
            beam(&mut self.detail, rim(i as f32), tip, 0.05, iron())?;
        }
        beam(&mut self.detail, tip, tip + Vec3::Y * 0.7, 0.08, iron())
    }

    fn tower(&mut self) -> EngineResult<()> {
        // Reserve the west tower base for the library. Upper lancets are
        // open all the way through so the moon and storm can silhouette it.
        let c = TOWER;
        self.wall([c.x, -1., c.z], [6.4, 15., 6.4])?;
        for (height, w) in [(6., 6.95), (12.8, 7.1), (13.5, 7.55), (22., 7.3)] {
            self.wall([c.x, height, c.z], [w, 0.55, w])?;
        }
        for i in 0..4 {
            let a = i as f32 * 90.;
            let at = c + Vec3::new(a.to_radians().sin() * 2.8, 14., a.to_radians().cos() * 2.8);
            self.set(
                Architecture::pointed(
                    Vec3::new(5.6, 8., 0.8),
                    3.3,
                    4.3,
                    2.95,
                    &self.cut,
                    self.seed,
                )?,
                at,
                a,
                false,
            )?;
            let edge = c + Vec3::new(
                if i < 2 { 2.86 } else { -2.86 },
                0.,
                if i % 2 == 0 { 2.86 } else { -2.86 },
            );
            self.wall([edge.x, -1., edge.z], [1.1, 24.5, 1.1])?;
            self.spire(edge + Vec3::Y * 23.5, 0.83, 3.8)?;
        }
        self.spire(c + Vec3::Y * 22.55, 3.6, 5.7)?;
        let bronze = rgb(135, 99, 51);
        self.detail
            .add_box(c + Vec3::Y * 19.35, [4.8, 0.35, 0.45], rgb(67, 46, 34))?;
        for (y, r, h) in [
            (18.45, 0.73, 1.55),
            (17.65, 0.91, 0.4),
            (17.32, 1.17, 0.27),
            (17., 0.17, 0.5),
        ] {
            let foot = c + Vec3::Y * y;
            self.detail.append_translated(
                &Mesh::cylinder(Vec3::ZERO, Vec3::Y, r, h, 16, bronze)?,
                foot,
            )?;
        }
        Ok(())
    }

    fn stables(&mut self) -> EngineResult<()> {
        let wood = rgb(92, 64, 43);
        for i in 0..4 {
            let z = -7. + i as f32 * 4.;
            for x in [-17.6, -14.] {
                let h = if x < -16. { 4.8 } else { 3.4 };
                let p = Vec3::new(x, h * 0.5 - 0.2, z);
                let half = Vec3::new(0.14, h * 0.5, 0.14);
                self.detail.add_box(p, half * 2., wood)?;
                let q = self.origin + p;
                self.solids.push((Place::new(q.x, q.y, q.z), half));
                beam(
                    &mut self.detail,
                    Vec3::new(x, 2.2, z),
                    Vec3::new(x, 3.12, z + 0.95),
                    0.15,
                    wood,
                )?;
            }
            beam(
                &mut self.detail,
                Vec3::new(-18.5, 4.88, z),
                Vec3::new(-13.32, 3., z),
                0.24,
                wood,
            )?;
        }
        for i in 0..34 {
            if (13..=19).contains(&i) || i == 22 {
                continue;
            }
            let z = -7.2 + i as f32 * 0.38;
            let p = Vec3::new(-15.9, 4.07, z);
            let k = (i % 3) * 7;
            crate::dungeon::add_turned_box(
                &mut self.detail,
                p,
                [
                    Vec3::new(0.94, -0.342, 0.),
                    Vec3::new(0.342, 0.94, 0.),
                    Vec3::Z,
                ],
                Vec3::new(2.74, 0.07, 0.18),
                rgb(76 + k, 53 + k, 39 + k),
            )?;
        }
        Ok(())
    }

    fn brazier(&mut self, base: Vec3) -> EngineResult<()> {
        self.wall([base.x, -0.65, base.z], [1.24, 1.88, 1.24])?;
        self.wall([base.x, 1.23, base.z], [1.53, 0.31, 1.53])?;
        for (y, r) in [(1.57, 0.44), (1.72, 0.57), (1.93, 0.71)] {
            for i in 0..12 {
                let rim = |k: f32| {
                    let a = k * std::f32::consts::TAU / 12.;
                    base + Vec3::new(a.cos() * r, y, a.sin() * r)
                };
                beam(
                    &mut self.detail,
                    rim(i as f32),
                    rim(i as f32 + 1.),
                    0.07,
                    iron(),
                )?;
                if y > 1.9 {
                    beam(
                        &mut self.detail,
                        base + Vec3::Y * 1.48,
                        rim(i as f32),
                        0.08,
                        iron(),
                    )?;
                }
            }
        }
        self.fires.push((self.origin + base + Vec3::Y * 1.78, true));
        Ok(())
    }
}

pub(super) fn bars(width: f32) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for i in -6..=6 {
        let x = i as f32 * (width - 0.24) / 12.;
        m.add_box([x, 0., 0.], [0.075, BAR_HEIGHT, 0.085], iron())?;
        for y in [-1.12, 0., 1.12] {
            m.add_box([x, y, 0.], [0.13, 0.13, 0.18], rgb(133, 103, 63))?;
        }
    }
    for y in [-1.12, 0., 1.12] {
        m.add_box([0., y, 0.], [width, 0.11, 0.12], iron())?;
    }
    Ok(m)
}

pub(super) fn lever() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    m.add_box([0., 0.27, 0.], [0.09, 0.62, 0.09], iron())?;
    m.append_translated(
        &Mesh::ball(Vec3::ZERO, 0.145, rgb(232, 155, 56))?,
        Vec3::Y * 0.62,
    )?;
    Ok(m)
}
