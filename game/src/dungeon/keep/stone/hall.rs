//! House Vane's last feast. The raised entrance looks down the aisle at the
//! empty throne. The pantry and the table break sight from the floor.
use super::*;
use crate::towns::landmarks::span;
use engine::SurfaceMaterial;
use std::f32::consts::TAU;

mod feast;
mod roof;

const AISLE: f32 = 0.04;
const GALLERY: f32 = crypt::BALCONY;
const EDGE: f32 = 24.;
const RUN: f32 = 5.6;
const STAIR: crypt::Flight = crypt::Flight {
    foot: Vec3::new(8.8, AISLE, EDGE + RUN),
    width: 2.6,
    rise: GALLERY - AISLE,
};
const BAYS: [f32; 3] = [22.5, 29.5, 36.5];
const EAVES: f32 = 10.5;
const WEST: f32 = -11.5;
const WALL_Z: f32 = 40.5;

pub(in crate::dungeon::keep) const TOAST: u8 = crate::glow::KEEP_TOAST;

/// A brief cold light travels through the lifted goblets about every 13 seconds.
pub(in crate::dungeon::keep) fn pulse(time: f32) -> f32 {
    let crest = 0.5 - 0.5 * (time * (TAU / 13.)).cos();
    0.08 + 1.8 * crest.powi(8)
}

pub(in crate::dungeon::keep) fn floor(p: Vec3) -> Option<f32> {
    if (5.4..=10.6).contains(&p.x) && (18.65..=EDGE).contains(&p.z) {
        return Some(GALLERY);
    }
    // The flight rises towards -Z, as does the rotated solid in gallery().
    STAIR.height_for_run(Vec3::new(p.x, p.y, 2. * STAIR.foot.z - p.z), RUN)
}

pub(in crate::dungeon::keep) const BREACH: [Vec3; 4] = roof::BREACH;

#[derive(Clone, Copy)]
pub(super) struct Lancet {
    pub(super) sill: Vec3,
    pub(super) across: Vec3,
    pub(super) span: f32,
    pub(super) spring: f32,
    pub(super) rise: f32,
}

fn lancets() -> impl Iterator<Item = Lancet> {
    [WEST, -WEST].into_iter().flat_map(|x| {
        BAYS.map(move |z| Lancet {
            sill: Vec3::new(x, 3.1, z),
            across: Vec3::Z * x.signum(),
            span: 3.6,
            spring: 4.45,
            rise: 2.35,
        })
    })
}

pub(in crate::dungeon::keep) fn windows() -> impl Iterator<Item = [Vec3; 4]> {
    lancets().map(Lancet::window)
}
impl Lancet {
    pub(super) fn window(self) -> [Vec3; 4] {
        let w = self;
        let half = w.across * (w.span * 0.5);
        let top = w.sill + Vec3::Y * (w.spring + w.rise);
        [w.sill - half, w.sill + half, top + half, top - half]
    }
}

/// The front edge of the servants' lobby, its height and the middle of its front.
const LOBBY: Vec3 = Vec3::new(-8.2, 4.62, 33.2);
/// Half the width of the panel in it.
const LOBBY_HALF: f32 = 2.24;

fn dark_oak() -> Color {
    rgb(66, 40, 27)
}
pub(super) fn oak() -> Color {
    rgb(87, 53, 35)
}
pub(super) fn brass() -> Color {
    rgb(194, 144, 74)
}

// All small detail is prepared once. Appending preserves each surface's
// material, including the candle flames and the cold light on the cups.
#[derive(Default)]
pub(super) struct Dress {
    pub(super) wood: Mesh,
    pub(super) metal: Mesh,
    flames: Mesh,
    pub(super) pulse: Mesh,
}

impl Dress {
    pub(super) fn finish(self, out: &mut Mesh, channel: u8) -> EngineResult<()> {
        for (mut layer, material) in [
            (self.wood, SurfaceMaterial::WOOD),
            (
                self.metal,
                SurfaceMaterial {
                    roughness: 0.43,
                    metallic: 0.68,
                    ..SurfaceMaterial::METAL
                },
            ),
            (
                self.flames,
                SurfaceMaterial {
                    emission: 4.,
                    ..SurfaceMaterial::GLOWING
                },
            ),
            (
                self.pulse,
                SurfaceMaterial {
                    emission: 1.75,
                    ..SurfaceMaterial::GLOWING
                }
                .on_glow_channel(channel),
            ),
        ] {
            layer.set_surface_material(material);
            out.append_translated(&layer, Vec3::ZERO)?;
        }
        Ok(())
    }
}

impl Builder {
    pub(super) fn banquet(&mut self) -> EngineResult<()> {
        let mut d = Dress::default();
        self.shell(&mut d)?;
        self.gallery(&mut d)?;
        self.trusses(&mut d)?;
        self.feast(&mut d)?;
        self.servants_lobby(&mut d)?;
        d.finish(&mut self.banquet_detail, TOAST)
    }

    /// An oak lobby against the west wall, over the door the servants came in
    /// by. Its front is the panel `dv_panel_hall` of the Keep's encounters:
    /// somebody still waits inside to clear the plates.
    fn servants_lobby(&mut self, d: &mut Dress) -> EngineResult<()> {
        let mid = Vec3::new((LOBBY.x + WEST + 0.5) * 0.5, 0., LOBBY.z);
        let deep = LOBBY.x - WEST - 0.5;
        for s in [-1., 1.] {
            let side = mid + Vec3::Z * (s * (LOBBY_HALF + 0.09));
            self.timber(d, Place::new(side.x, LOBBY.y * 0.5, side.z), Vec3::new(deep, LOBBY.y, 0.18), oak())?;
            // Rails and a stile break the broad side as they do on the front.
            for y in [0.12, 1.55, 2.95, LOBBY.y - 0.16] {
                d.wood.add_box(side + Vec3::new(0., y, s * 0.11), [deep, 0.2, 0.05], dark_oak())?;
            }
            for dx in [-0.44, 0.44] {
                d.wood.add_box(side + Vec3::new(dx * deep, LOBBY.y * 0.5, s * 0.105), [0.18, LOBBY.y, 0.05], dark_oak())?;
            }
        }
        let wide = LOBBY_HALF * 2. + 0.36;
        self.timber(d, Place::new(mid.x, LOBBY.y + 0.09, mid.z), Vec3::new(deep, 0.18, wide), oak())?;
        for (y, out, high) in [(0.02, 0.05, 0.14), (0.2, 0.13, 0.12), (0.34, 0.08, 0.1)] {
            d.wood.add_box(
                [mid.x + out * 0.5, LOBBY.y + y + high * 0.5, mid.z],
                [deep + out, high, wide + out * 2.],
                dark_oak(),
            )?;
        }
        // The V of the house, on the cornice over the panel.
        for s in [-1., 1.] {
            let foot = Vec3::new(LOBBY.x + 0.16, LOBBY.y + 0.42, LOBBY.z);
            let top = foot + Vec3::new(0., 0.52, s * 0.24);
            beam(&mut d.metal, foot, top, 0.07, brass())?;
        }
        Ok(())
    }

    /// Keep a solid and its visible extent together for the host and character.
    /// Mutate fitted timber only via timber(), including pitched roof panels.
    pub(super) fn timber(
        &mut self,
        d: &mut Dress,
        mut pose: Place,
        size: Vec3,
        color: Color,
    ) -> EngineResult<()> {
        let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| pose.to_matrix().transform_vector3(v));
        crate::dungeon::add_turned_box(&mut d.wood, pose.position, axes, size * 0.5, color)?;
        pose.position += self.origin;
        self.solids.push((pose, size * 0.5));
        Ok(())
    }

    fn shell(&mut self, d: &mut Dress) -> EngineResult<()> {
        for x in [WEST, -WEST] {
            self.wall([x, -0.5, 29.325], [1., 3.6, 21.35])?;
            self.wall([x, 3.1, 18.825], [1., EAVES - 3.1, 0.35])?;
            for z in [19.25, 26., 33., 39.7] {
                let post = Vec3::new(x.signum() * 10.74, 0., z);
                self.wall(post.to_array(), [0.75, EAVES, 0.86])?;
                for y in [0., 2.85, 8.85, 9.36] {
                    self.wall((post + Vec3::Y * y).to_array(), [1.12, 0.32, 1.14])?;
                }
                if z == 26. || z == 33. {
                    d.pennant(post + Vec3::Y * 8.9, -Vec3::X * x.signum())?;
                }
            }
        }
        // Rooms meet at the back of the high table. The arch itself supplies
        // the visibility portal, so it cannot drift away from its jambs.
        let width = (12. - LIBRARY_X) * 2.;
        self.wall(
            [-width * 0.5, AISLE, WALL_Z],
            [24. - width, EAVES - AISLE, 1.],
        )?;
        let arch = Architecture::pointed(
            Vec3::new(width, EAVES - AISLE, 1.),
            3.4,
            3.7,
            2.2,
            &self.cut,
            self.seed,
        )?;
        let sill = Vec3::new(LIBRARY_X, AISLE, WALL_Z);
        self.library_door = Some(
            arch.opening()
                .expect("pointed library arch")
                .map(|v| v + sill + self.origin),
        );
        self.set(arch, sill, 0., false)?;
        for w in lancets() {
            let size = Vec3::new(7., EAVES - w.sill.y, 1.);
            self.set(
                Architecture::pointed(size, w.span, w.spring, w.rise, &self.cut, self.seed)?,
                w.sill,
                90.,
                false,
            )?;
            d.tracery(w)?;
        }
        self.wall([0., 8.8, 18.25], [24., EAVES - 8.8, 0.8])?;
        Ok(())
    }

    fn gallery(&mut self, d: &mut Dress) -> EngineResult<()> {
        self.wall(
            [8., -0.4, (18.65 + EDGE) * 0.5],
            [5.2, GALLERY + 0.4, EDGE - 18.65],
        )?;
        self.set(
            Architecture::stair(
                STAIR.width,
                STAIR.rise,
                RUN,
                STAIR.steps(),
                &self.cut,
                self.seed,
            )?,
            STAIR.foot,
            180.,
            false,
        )?;
        // Interrupted balustrades, with a continuous low stone toe.
        for (a, b) in [
            (
                Vec3::new(5.55, GALLERY, 18.85),
                Vec3::new(5.55, GALLERY, 23.85),
            ),
            (
                Vec3::new(5.55, GALLERY, 23.85),
                Vec3::new(7.25, GALLERY, 23.85),
            ),
            (
                Vec3::new(10.43, GALLERY, 18.85),
                Vec3::new(10.43, GALLERY, 23.85),
            ),
        ] {
            self.timber(
                d,
                span(a, b, 0.15),
                Vec3::new(0.20, 0.3, a.distance(b)),
                oak(),
            )?;
            let n = (a.distance(b) / 0.42).round() as i32;
            for k in 0..=n {
                let p = a.lerp(b, k as f32 / n as f32);
                let intact = k <= n / 2 || k >= n - 2;
                let top = if intact {
                    0.95
                } else {
                    0.44 + (k % 3) as f32 * 0.11
                };
                let r = if k == 0 || k == n { 0.17 } else { 0.09 };
                d.wood
                    .add_box(p + Vec3::Y * (top * 0.5), [r, top, r], oak())?;
                d.metal.add_box(
                    p + Vec3::Y * (top - 0.03),
                    [r + 0.03, 0.08, r + 0.03],
                    brass(),
                )?;
            }
            for (s, t) in [(0., 0.5), (1. - 2. / n as f32, 1.)] {
                let from = a.lerp(b, s);
                let to = a.lerp(b, t);
                self.timber(
                    d,
                    span(from, to, 0.96),
                    Vec3::new(0.16, 0.12, from.distance(to)),
                    oak(),
                )?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn feast_gallery_steps_rise_to_the_entry() {
        let mut previous = AISLE;
        for i in 0..STAIR.steps() {
            let z = STAIR.foot.z - RUN * (i as f32 + 0.5) / STAIR.steps() as f32;
            let y = floor(Vec3::new(STAIR.foot.x, 0., z)).unwrap();
            assert!((y - previous - STAIR.rise / STAIR.steps() as f32).abs() < 0.001);
            previous = y;
        }
        assert!((previous - floor(Vec3::new(7., 0., 21.)).unwrap()).abs() < 0.001);
        assert!(floor(Vec3::new(4.3, 0., 27.)).is_none());
        assert_eq!(windows().count(), 6);
        for [a, b, c, d] in windows().chain([BREACH]) {
            assert!(a.distance(b) > 3. && a.distance(d) > 3.);
            assert!((a + c - b - d).length() < 0.001);
        }
        for module in [include_str!("hall/feast.rs"), include_str!("hall/roof.rs")] {
            assert!(!module.contains(".solids") && !module.contains("add_collider_box("));
        }
        assert!(pulse(6.5) > 20. * pulse(0.));
    }
}
