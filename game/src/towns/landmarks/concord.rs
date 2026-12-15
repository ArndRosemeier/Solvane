//! The Concord crossing. One profile owns the visible road, its rigid bodies,
//! the host's walk surface and the feet restored after a save.
//! The road rises for two bays, then rides high above the shipping lane.

use super::{beam, span, Art};
use crate::land::{add_arch, add_box};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use std::f32::consts::{FRAC_PI_2, PI};

const BAY: f32 = 40.;
const BAYS: usize = 17;
const GATE: usize = 4;
const HALF: f32 = 6.;
const PIER: f32 = 3.2;
const SPRING: f32 = 21.;
const APRON: f32 = 2. * BAY;

/// Mutate only via Concord::find. No per-frame terrain sampling on the bridge.
#[derive(Clone, Copy)]
pub(in crate::towns) struct Concord {
    foot: Vec3,
    sea: f32,
}

impl Concord {
    pub(in crate::towns) fn find(land: &Continent) -> Option<Self> {
        let [x, z] = land
            .map
            .places
            .iter()
            .find(|p| p.id == "concord_abutment")?
            .at;
        Some(Self {
            foot: Vec3::new(x, land.height(x, z) + 0.045, z),
            sea: land.map.frame.sea_level_m,
        })
    }

    pub(in crate::towns) fn road(self) -> impl Iterator<Item = ([f32; 2], [f32; 2], f32, bool)> {
        let at = move |i: usize| [self.foot.x, self.foot.z + i as f32 * BAY];
        (0..BAYS).map(move |i| (at(i), at(i + 1), HALF * 2., i < GATE))
    }

    fn rise(self, s: f32) -> f32 {
        (s / APRON).clamp(0., 1.) * (self.sea + 32. - self.foot.y).max(3.)
    }

    pub(in crate::towns) fn deck(self, x: f32, z: f32) -> Option<f32> {
        let s = z - self.foot.z;
        ((x - self.foot.x).abs() <= HALF && (0. ..=BAYS as f32 * BAY).contains(&s))
            .then(|| self.foot.y + self.rise(s))
    }

    pub(in crate::towns) fn floor(self, [x, y, z]: [f32; 3]) -> Option<f32> {
        // A swimmer or a diver below an arch stays below the road.
        self.deck(x, z).filter(|h| y >= *h - 0.65)
    }

    pub(super) fn build(self, art: &mut Art) -> EngineResult<()> {
        // Short sections have independent culling bounds when seen end-on.
        for start in (0..BAYS).step_by(4) {
            let at = self.foot + Vec3::Z * start as f32 * BAY;
            let mut section = Section {
                at,
                art,
                stone: Mesh::new(),
                trim: Mesh::new(),
                glow: Mesh::new(),
            };
            for i in start..(start + 4).min(BAYS) {
                let s = i as f32 * BAY;
                let here = Vec3::new(0., self.rise(s), (i - start) as f32 * BAY);
                let next = Vec3::new(0., self.rise(s + BAY), here.z + BAY);
                section.bay(here, next, i)?;
                if i == 0 {
                    section.pier(here, self.sea - at.y, i)?;
                }
                section.pier(next, self.sea - at.y, i + 1)?;
            }
            section.finish()?;
        }
        Ok(())
    }
}

struct Section<'a> {
    at: Vec3,
    art: &'a mut Art,
    stone: Mesh,
    trim: Mesh,
    glow: Mesh,
}

fn block(m: &mut Mesh, p: Vec3, size: Vec3, c: Color) -> EngineResult<()> {
    add_box(m, &Mat4::from_translation(p), size, c)
}

fn ashlar() -> Color {
    rgb(239, 221, 191)
}
fn coping() -> Color {
    rgb(252, 237, 210)
}
fn shadow() -> Color {
    rgb(137, 133, 126)
}

impl Section<'_> {
    fn finish(mut self) -> EngineResult<()> {
        self.stone
            .set_surface_material(SurfaceMaterial::STONE.with_variation(48., 5.));
        texture_layer(FacadeLayer::Limestone).apply_triplanar(&mut self.stone)?;
        self.glow.set_surface_material(SurfaceMaterial {
            emission: 3.5,
            ..SurfaceMaterial::DEFAULT
        });
        self.trim.append_translated(&self.glow, Vec3::ZERO)?;
        let at = Place {
            position: self.at,
            ..Place::default()
        };
        self.art.add(self.stone, at);
        self.art.add(self.trim, at);
        Ok(())
    }

    fn solid(&mut self, p: Vec3, size: Vec3) {
        self.art.solid(
            Place {
                position: self.at + p + Vec3::Y * size.y * 0.5,
                ..Place::default()
            },
            size * 0.5,
        );
    }

    /// The mesh and collision box have exactly the same normal, lift and length.
    fn rail(
        &mut self,
        a: Vec3,
        b: Vec3,
        lift: f32,
        w: f32,
        h: f32,
        color: Color,
        solid: bool,
    ) -> EngineResult<()> {
        let pose = span(a, b, lift);
        let half = Vec3::new(w, h, a.distance(b) + 0.014) * 0.5;
        let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| pose.to_matrix().transform_vector3(v));
        crate::dungeon::add_turned_box(&mut self.stone, pose.position, axes, half, color)?;
        if solid {
            self.art.solid(
                Place {
                    position: pose.position + self.at,
                    ..pose
                },
                half,
            );
        }
        Ok(())
    }

    fn bay(&mut self, a: Vec3, b: Vec3, index: usize) -> EngineResult<()> {
        self.rail(a, b, -0.6, HALF * 2., 1.2, coping(), true)?;
        let spring = a.y - SPRING;
        let open = BAY - PIER * 2.;
        let mid = Vec3::new(0., spring, a.z + BAY * 0.5);
        let arch = Mat4::from_translation(mid) * Mat4::from_rotation_y(FRAC_PI_2);
        add_arch(
            &mut self.stone,
            &arch,
            Vec3::new(open, SPRING - 2.2, 10.6),
            ashlar(),
        )?;
        // A wedge above the level arch carries the rising approach.
        let mut wedge = Mat4::from_translation(mid + Vec3::Y * (SPRING - 2.25));
        wedge.z_axis.y = (b.y - a.y) / BAY;
        if b.y > a.y {
            // Fill the triangular spandrel behind the sloping cornice.
            let mut fill = Mat4::from_translation(mid + Vec3::Y * (SPRING - 2.25));
            fill.y_axis.y = 1.;
            let h = b.y - a.y;
            for k in 0..16 {
                let d = BAY / 16.;
                let mut m = fill;
                m.w_axis.z += (k as f32 + 0.5) * d - BAY * 0.5;
                add_box(
                    &mut self.stone,
                    &m,
                    Vec3::new(10.6, h * (k + 1) as f32 / 16., d),
                    ashlar(),
                )?;
            }
            wedge.w_axis.y += h * 0.5;
        }
        add_box(
            &mut self.stone,
            &wedge,
            Vec3::new(10.65, 1.3, BAY),
            ashlar(),
        )?;
        for sign in [-1., 1.] {
            let d = Vec3::X * (sign * 5.58);
            self.rail(a + d, b + d, 0.65, 0.68, 1.3, ashlar(), true)?;
            self.rail(a + d, b + d, 1.36, 0.84, 0.14, coping(), false)?;
            self.rail(a + d, b + d, -1.16, 0.84, 0.30, shadow(), false)?;
            self.rail(a + d, b + d, -1.52, 0.60, 0.39, coping(), false)?;
            // A second arch ring projects beyond the spandrel. Dark joints and
            // a proud keystone give each opening a readable rhythm at sea level.
            for k in 0..23 {
                let phi = PI * (k as f32 + 0.5) / 23.;
                let key = k == 11;
                let frame = arch
                    * Mat4::from_translation(Vec3::Z * 5.46 * sign)
                    * Mat4::from_rotation_z(phi - FRAC_PI_2)
                    * Mat4::from_translation(Vec3::Y * (open * 0.5 - 0.10));
                let dye = if k % 4 == 0 {
                    rgb(217, 200, 172)
                } else {
                    coping()
                };
                add_box(
                    &mut self.stone,
                    &frame,
                    Vec3::new(
                        2.31,
                        if key { 2.25 } else { 1.3 },
                        if key { 0.9 } else { 0.5 },
                    ),
                    dye,
                )?;
            }
            for k in 1..8 {
                let base = a.lerp(b, k as f32 / 8.) + d;
                block(
                    &mut self.stone,
                    base - Vec3::Y * 1.25,
                    Vec3::new(0.94, 2.77, 0.69),
                    coping(),
                )?;
                if k % 2 == 0 {
                    let light = base + Vec3::Y * 1.52;
                    block(
                        &mut self.trim,
                        light,
                        Vec3::new(0.22, 0.86, 0.22),
                        rgb(77, 57, 38),
                    )?;
                    block(
                        &mut self.glow,
                        light + Vec3::Y * 0.86,
                        Vec3::new(0.39, 0.61, 0.39),
                        rgb(255, 175, 76),
                    )?;
                    block(
                        &mut self.trim,
                        light + Vec3::Y * 1.47,
                        Vec3::new(0.59, 0.16, 0.59),
                        rgb(118, 81, 39),
                    )?;
                    // Shade the bulb with bronze mullions and a stepped cap.
                    for x in [-0.20, 0.20] {
                        for z in [-0.20, 0.20] {
                            block(
                                &mut self.trim,
                                light + Vec3::new(x, 0.81, z),
                                Vec3::new(0.054, 0.68, 0.054),
                                rgb(75, 47, 37),
                            )?;
                        }
                    }
                    for (y, width, rise) in
                        [(0.8, 0.53, 0.1), (1.63, 0.40, 0.12), (1.75, 0.17, 0.17)]
                    {
                        block(
                            &mut self.trim,
                            light + Vec3::Y * y,
                            Vec3::new(width, rise, width),
                            rgb(58, 118, 112),
                        )?;
                    }
                    if index < GATE && k == 4 && sign < 0. {
                        self.art
                            .lanterns
                            .push(self.at + light + Vec3::Y * 1.12 + Vec3::X * 0.42);
                    }
                }
            }
        }
        Ok(())
    }

    fn pier(&mut self, p: Vec3, sea: f32, index: usize) -> EngineResult<()> {
        let bed = Vec3::new(0., sea - 34., p.z);
        let high = p.y - bed.y;
        let size = Vec3::new(10.75, high - 1.6, 2. * PIER);
        block(&mut self.stone, bed, size, ashlar())?;
        self.solid(bed, size);
        let base = Vec3::new(0., sea - 8., p.z);
        let rise = (p.y - sea - SPRING).max(0.);
        for (dy, w, h, z) in [
            (-SPRING - 0.8, 12.2, 0.8, 7.3),
            (-SPRING, 12.6, 0.46, 7.7),
            (-2.2, 12.8, 1.1, 7.3),
            (-1.1, 13., 1., 7.8),
        ] {
            block(
                &mut self.stone,
                p + Vec3::Y * dy,
                Vec3::new(w, h, z),
                coping(),
            )?;
        }
        if rise > 0. {
            // Broad stepped footings darken towards the tide mark.
            for (dy, w, h, z, dye) in [
                (0., 14.6, 10.1, 10.2, shadow()),
                (10.1, 13.7, 1., 9.2, ashlar()),
                (11.1, 13., 0.55, 8.6, coping()),
            ] {
                let size = Vec3::new(w, h, z);
                let start = base + Vec3::Y * dy;
                block(&mut self.stone, start, size, dye)?;
                self.solid(start, size);
            }
        }
        for sign in [-1., 1.] {
            let side = Vec3::X * 5.55 * sign;
            let top = p + side;
            block(
                &mut self.stone,
                top - Vec3::Y * SPRING,
                Vec3::new(1.11, SPRING + 1.6, 2.65),
                coping(),
            )?;
            for dz in [-2.4, 2.4] {
                let point = top + Vec3::Z * dz;
                block(
                    &mut self.stone,
                    point - Vec3::Y * 19.5,
                    Vec3::new(0.52, 15.2, 0.55),
                    shadow(),
                )?;
                block(
                    &mut self.stone,
                    point - Vec3::Y * 19.9,
                    Vec3::new(0.9, 0.7, 0.95),
                    coping(),
                )?;
            }
            if index % 4 == 0 || index == BAYS {
                self.tower(top)?;
            }
        }
        if index == GATE || index == BAYS {
            self.grille(p)?;
        }
        Ok(())
    }

    fn tower(&mut self, p: Vec3) -> EngineResult<()> {
        for (h, w, t) in [
            (-0.2, 3.2, 2.6),
            (2.4, 3.6, 0.38),
            (5.5, 3.95, 0.48),
            (6., 3.45, 0.32),
        ] {
            block(
                &mut self.stone,
                p + Vec3::Y * h,
                Vec3::new(w, t, w),
                coping(),
            )?;
        }
        for dx in [-1.22, 1.22] {
            for dz in [-1.22, 1.22] {
                block(
                    &mut self.stone,
                    p + Vec3::new(dx, 2.74, dz),
                    Vec3::new(0.67, 2.8, 0.67),
                    ashlar(),
                )?;
            }
        }
        block(
            &mut self.glow,
            p + Vec3::Y * 3.1,
            Vec3::new(0.85, 1.9, 0.85),
            rgb(255, 162, 63),
        )?;
        for k in 0..5 {
            let w = 3.6 - 0.65 * k as f32;
            block(
                &mut self.trim,
                p + Vec3::Y * (6.32 + k as f32 * 0.37),
                Vec3::new(w, 0.38, w),
                rgb(61, 131, 119),
            )?;
        }
        self.solid(p, Vec3::new(3.2, 6.32, 3.2));
        Ok(())
    }

    fn grille(&mut self, p: Vec3) -> EngineResult<()> {
        let bronze = rgb(104, 67, 40);
        let lintel = Vec3::new(11.2, 0.72, 1.4);
        block(&mut self.stone, p + Vec3::Y * 5.27, lintel, coping())?;
        for k in -10..=10 {
            block(
                &mut self.trim,
                p + Vec3::X * (k as f32 * 0.39),
                Vec3::new(0.11, 5.3, 0.17),
                bronze,
            )?;
        }
        for h in [0.2, 1.7, 4.7] {
            block(
                &mut self.trim,
                p + Vec3::Y * h,
                Vec3::new(8.5, 0.19, 0.25),
                bronze,
            )?;
        }
        for sign in [-1., 1.] {
            beam(
                &mut self.trim,
                p + Vec3::new(0., 1.7, -0.16),
                p + Vec3::new(sign * 4., 4.7, -0.16),
                0.14,
                rgb(214, 157, 72),
            )?;
        }
        self.solid(p, Vec3::new(8.6, 5.9, 0.25));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "slow: builds the Outer Isle, the Cinderwick harbour and the Concord road"]
    fn cinderwick_working_port_and_concord_approach() {
        use crate::towns::MapTowns;
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let land = std::sync::Arc::new(
            crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap(),
        );
        let towns = MapTowns::new(land.clone());
        let town = towns.plan_of("cinderwick").unwrap();
        let art = Art::prepare("cinderwick", &town.plan, &land)
            .unwrap()
            .unwrap();
        assert!(town.plan.harbour.is_some());
        assert!(
            art.meshes
                .iter()
                .filter(|(_, _, speed)| matches!(speed, super::super::Motion::Spin(_)))
                .count()
                >= 4
        );
        assert!(art.steam.len() >= 4);
        assert!(art.leaves.is_some(), "the market has trained ivy");
        // Compare the actual terrain sampler against the undecorated plan.
        // Some paving must show through and the busiest patches must break it up.
        let [cx, cz] = town.plan.centre;
        let mut range = (1_f32, 0_f32);
        for i in -10..=10 {
            for j in -10..=10 {
                let (x, z) = (cx as f32 + i as f32, cz as f32 + j as f32);
                let base = town.ground.paint(x as f64, z as f64);
                if base.paved < 0.9 {
                    continue;
                }
                let seen = towns.paint(x, z).unwrap();
                assert_eq!((seen.green, seen.ruts), (base.green, base.ruts));
                let dirt = base.paved - seen.paved;
                range = (range.0.min(dirt), range.1.max(dirt));
            }
        }
        assert!(range.0 < 0.35 && range.1 > 0.65, "market wear {range:?}");
        let (_, hook, _) = art
            .meshes
            .iter()
            .find(|(_, _, motion)| matches!(motion, super::super::Motion::Cargo))
            .expect("a clear quay site for the hoist");
        println!(
            "Cinderwick hook {:?} yaw {}, market {:?}, quay {:?}",
            hook.position,
            hook.yaw_degrees,
            town.plan.centre,
            town.plan.harbour.as_ref().unwrap().approach()
        );
        super::super::tests::check_quay(&towns, &town.plan, &land, &art);
        let span = Concord::find(&land).unwrap();
        assert_eq!(towns.concord_road().take_while(|bay| bay.3).count(), GATE);
        assert!(town.plan.farmland.props.is_empty());
        let mut y = span.foot.y;
        for i in 0..=GATE * 80 {
            let at = span.foot + Vec3::Z * i as f32 * 0.5;
            let deck = span.deck(at.x, at.z).unwrap();
            assert!(land.height(at.x, at.z) < deck + 0.25, "buried at {at:?}");
            assert_eq!(towns.restore_floor([at.x, y, at.z]), deck);
            let blocked = art.solids.iter().any(|(place, half)| {
                let p = Vec3::new(at.x, deck + 1., at.z);
                (place.to_matrix().inverse().transform_point3(p).abs() - *half).max_element() <= 0.
            });
            assert_eq!(blocked, i == GATE * 80, "walk at {at:?}");
            y = deck;
        }
    }

    #[test]
    fn concord_deck_rises_without_lifting_swimmers() {
        let span = Concord {
            foot: Vec3::new(10., 15., -4.),
            sea: 0.,
        };
        let mut y = span.foot.y;
        for i in 0..=GATE * 80 {
            let z = span.foot.z + i as f32 * 0.5;
            let deck = span.floor([10., y, z]).unwrap();
            assert!((y - deck).abs() < 0.25);
            assert_eq!(span.floor([10., 0., z]), None);
            assert_eq!(span.floor([17., deck, z]), None);
            y = deck;
        }
        assert_eq!(y, 32.);
        let town = include_str!("../../towns.rs");
        assert!(town.contains("span.floor(feet)") && town.contains("span.deck(x, z)"));
        assert!(!town.contains("concord_abutment"));
        assert!(span
            .deck(10., span.foot.z + BAY * BAYS as f32 + 0.1)
            .is_none());
    }
}
