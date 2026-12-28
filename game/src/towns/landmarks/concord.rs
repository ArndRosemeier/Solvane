//! The Concord crossing. One profile owns the visible road, its rigid bodies,
//! the host's walk surface and the feet restored after a save.
//! Two ramps cradle a level shipping lane. The pilot pier stays off the road.

use super::stonework::taper;
use super::{beam, span, Art};
use crate::land::{add_arch, add_box};
use engine::prelude::*;
use engine::solids::Solid;
use engine::texgen::MedievalLayer;
use solvane_areas::continent::Continent;
use solvane_areas::noise::Rng;
use std::f32::consts::{FRAC_PI_2, PI};

mod lantern_house;
mod mended;
mod refuge;
mod storm;
mod teeth;

const BAY: f32 = 40.;
const BAYS: usize = 17;
const REFUGE: usize = 9;
const LENGTH: f32 = BAY * BAYS as f32;
const CLEARANCE: f32 = 32.;
const HALF: f32 = 6.;
const PIER: f32 = 3.2;
const SPRING: f32 = 21.;
const APRON: f32 = 2. * BAY;
/// The pilots' stair in the west and the gallery in the east reach less far from the middle.
const ASIDE: f32 = 26.;

/// Mutate only via Concord::find. No per-frame terrain sampling on the bridge.
#[derive(Clone, Copy)]
pub(in crate::towns) struct Concord {
    foot: Vec3,
    landing: Vec3,
    sea: f32,
    beacon: Vec3,
    temple: Vec3,
}

impl Concord {
    pub(in crate::towns) fn find(land: &Continent) -> Option<Self> {
        let pad = |id: &str| {
            let [x, z] = land.map.places.iter().find(|p| p.id == id)?.at;
            Some(Vec3::new(x, land.height(x, z) + 0.045, z))
        };
        let foot = pad("concord_abutment")?;
        let landing = pad("solkara_landing")?;
        if foot.x != landing.x || landing.z - foot.z != LENGTH {
            return None;
        }
        Some(Self {
            foot,
            landing,
            sea: land.map.frame.sea_level_m,
            beacon: super::solkara::beacon(land)?,
            temple: super::solkara::temple(land)?,
        })
    }

    /// Keep both skylines in the approach from the other shore. One Cinderwick
    /// worker owns all 17 bays even if both ends are visible through portals.
    pub(in crate::towns) fn stream_distance(self, id: &str, views: &[Vec3]) -> f32 {
        let end = match id {
            "cinderwick" => self.landing,
            "solkara" => self.foot,
            _ => return f32::MAX,
        };
        // The extra approach covers the refuge and the walk to the far market
        // without extending the full town radius another 680 m out to sea.
        crate::towns::view_distance([end.x, end.z], views) + crate::towns::NEAR_M - 450.
    }

    pub(in crate::towns) fn foot(self) -> Vec3 {
        self.foot
    }

    /// Behind the winch on the fitters' gallery, on its boards.
    pub(in crate::towns) fn strongbox(self) -> Vec3 {
        self.gap() + mended::STRONGBOX
    }

    /// The first pier of the iron span, at sea level under the road's middle.
    fn gap(self) -> Vec3 {
        Vec3::new(self.foot.x, self.sea, self.foot.z + mended::FROM as f32 * BAY)
    }

    fn refuge(self) -> Vec3 {
        Vec3::new(self.foot.x, self.sea, self.foot.z + REFUGE as f32 * BAY)
    }

    pub(in crate::towns) fn dial(self) -> [f32; 3] {
        (self.refuge() + refuge::DIAL).to_array()
    }

    pub(in crate::towns) fn road(self) -> impl Iterator<Item = ([f32; 2], [f32; 2], f32, bool)> {
        let at = move |i: usize| [self.foot.x, self.foot.z + i as f32 * BAY];
        (0..BAYS).map(move |i| (at(i), at(i + 1), HALF * 2., true))
    }

    fn height(self, s: f32) -> f32 {
        let crown = self.sea + CLEARANCE;
        if s < APRON {
            self.foot.y + (crown - self.foot.y) * (s / APRON)
        } else if s > LENGTH - APRON {
            self.landing.y + (crown - self.landing.y) * ((LENGTH - s) / APRON)
        } else {
            crown
        }
    }

    pub(in crate::towns) fn deck(self, x: f32, z: f32) -> Option<f32> {
        let s = z - self.foot.z;
        let dx = x - self.foot.x;
        if dx.abs() <= HALF && (0. ..=LENGTH).contains(&s) {
            return Some(self.height(s));
        }
        refuge::floor(dx, s - REFUGE as f32 * BAY)
            .or_else(|| mended::floor(dx, s - mended::FROM as f32 * BAY))
            .map(|h| self.sea + h)
    }

    /// Whether the road, its walls or its foot towers stand within `margin`.
    pub(in crate::towns) fn covers(self, x: f32, z: f32, margin: f32) -> bool {
        (x - self.foot.x).abs() < HALF + 1.5 + margin
            && (self.foot.z - 3. - margin..=self.landing.z + 3. + margin).contains(&z)
    }

    /// Where feet can go on the crossing: the road, the pilots' stair and the fitters' gallery,
    /// each cut off at its edge.
    pub(in crate::towns) fn walk_map(self, art: &Art) -> crate::nav::WalkMap {
        let (w, e) = (self.foot.x - ASIDE, self.foot.x + ASIDE);
        let laid = art.outposts.iter().flatten().filter(|(at, _)| at.pitch_degrees.abs() <= 1.);
        let laid = laid.map(|(at, half)| Solid::cuboid(at.position, *half, at.yaw_degrees));
        let solids = laid.chain(art.bodies().copied()).filter(|s| {
            let (a, b) = s.bounds_xz();
            b.x > w && a.x < e && b.y > self.foot.z && a.y < self.landing.z
        });
        crate::nav::WalkMap::decks([w, self.foot.z, e, self.landing.z], solids, |x, z| self.deck(x, z))
    }

    pub(in crate::towns) fn floor(self, [x, y, z]: [f32; 3]) -> Option<f32> {
        // A swimmer or a diver below an arch stays below the road.
        self.deck(x, z).filter(|h| y >= *h - 0.65)
    }

    pub(in crate::towns) fn build(self, art: &mut Art, land: &Continent) -> EngineResult<()> {
        art.outpost(|post| self.crossing(post))?;
        art.outpost(|post| mended::yard::build(post, land, self.foot))?;
        teeth::build(land, art)
    }

    fn crossing(self, art: &mut Art) -> EngineResult<()> {
        // Short sections have independent culling bounds when seen end-on.
        for start in (0..BAYS).step_by(4) {
            let at = Vec3::new(self.foot.x, self.sea, self.foot.z + start as f32 * BAY);
            if start == mended::FROM {
                mended::build(art, at)?;
                continue;
            }
            let mut section = Section {
                at,
                art,
                stone: Mesh::new(),
                paving: Mesh::new(),
                trim: Mesh::new(),
                glow: Mesh::new(),
            };
            for i in start..(start + 4).min(BAYS) {
                let s = i as f32 * BAY;
                let here = Vec3::new(0., self.height(s) - at.y, (i - start) as f32 * BAY);
                let next = Vec3::new(0., self.height(s + BAY) - at.y, here.z + BAY);
                section.bay(here, next, i)?;
                if i == 0 {
                    section.pier(here, self, i)?;
                }
                section.pier(next, self, i + 1)?;
            }
            if start == storm::FROM {
                storm::wreck(&mut section)?;
            }
            // Fifteen hundred winters over the sea.
            section.stone.set_growth(Growth { moss: 0.1, lichen: 0.16, stains: 0.62 })?;
            section.finish()?;
        }
        refuge::build(art, self.refuge(), self.beacon, self.temple)
    }
}

struct Section<'a> {
    at: Vec3,
    art: &'a mut Art,
    stone: Mesh,
    /// The road's own flags, darker than the walls and worn by carts.
    paving: Mesh,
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
        crate::towns::landmarks::limestone(&mut self.stone)?;
        self.glow.set_surface_material(SurfaceMaterial {
            emission: 1.35,
            ..SurfaceMaterial::DEFAULT
        });
        self.trim.set_surface_material(SurfaceMaterial {
            roughness: 0.54,
            metallic: 0.55,
            ..SurfaceMaterial::METAL.with_variation(71., 3.5)
        });
        self.trim.append_translated(&self.glow, Vec3::ZERO)?;
        let at = Place {
            position: self.at,
            ..Place::default()
        };
        self.art.add(self.stone, at);
        if self.paving.face_count() > 0 {
            self.paving.set_surface_material(SurfaceMaterial::STONE.with_variation(48., 5.));
            texture_layer(MedievalLayer::Flagstone).apply_triplanar(&mut self.paving)?;
            self.art.add(self.paving, at);
        }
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
        self.rail(a, b, -0.65, HALF * 2., 1.1, coping(), false)?;
        // Feet stand on the flags laid over it.
        let pose = span(a, b, -0.6);
        let bed = Vec3::new(HALF * 2., 1.2, a.distance(b) + 0.014) * 0.5;
        self.art.solid(Place { position: pose.position + self.at, ..pose }, bed);
        self.pave(a, b, index)?;
        // The level arch springs from the lower end on either shore.
        let spring = a.y.min(b.y) - SPRING;
        let open = BAY - PIER * 2.;
        let mid = Vec3::new(0., spring, a.z + BAY * 0.5);
        let arch = Mat4::from_translation(mid) * Mat4::from_rotation_y(FRAC_PI_2);
        add_arch(
            &mut self.stone,
            &arch,
            Vec3::new(open, SPRING - 2.2, 10.6),
            ashlar(),
        )?;
        self.cornice(mid, b.y - a.y)?;
        for sign in [-1., 1.] {
            self.parapet_run(a, b, index, arch, open, sign)?;
        }
        Ok(())
    }

    /// Flags between two raised kerbs, laid in short lengths that settled
    /// each in its own way, with two ruts where the carts go.
    fn pave(&mut self, a: Vec3, b: Vec3, index: usize) -> EngineResult<()> {
        let mut rng = Rng::new(index as u64 * 53 + 11);
        const LENGTHS: usize = 10;
        for k in 0..LENGTHS {
            let (p, q) = (a.lerp(b, k as f32 / LENGTHS as f32), a.lerp(b, (k + 1) as f32 / LENGTHS as f32));
            // No two lengths end on one line: a low sun drew the ruts' edges
            // down the whole road as two bright threads.
            let edges = [-2.6, -1.5, 1.5, 2.6].map(|x: f32| x + rng.range([-0.11, 0.11]));
            let strips = [(-4.9, edges[0], 0.), (edges[0], edges[1], 0.005), (edges[1], edges[2], 0.), (edges[2], edges[3], 0.005), (edges[3], 4.9, 0.)];
            for (west, east, sunk) in strips {
                let (x, w) = ((west + east) * 0.5, east - west);
                let tone = rng.range([0.86, 1.]);
                let dye = rgb((255. * tone) as u8, (240. * tone) as u8, (214. * tone) as u8);
                let d = Vec3::X * x;
                let frame = span(p + d, q + d, -0.075 - sunk - rng.range([0., 0.008]));
                let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| frame.to_matrix().transform_vector3(v));
                let half = Vec3::new(w, 0.15, p.distance(q)) * 0.5;
                crate::dungeon::add_turned_box(&mut self.paving, frame.position, axes, half, dye)?;
            }
            for sign in [-1., 1.] {
                let d = Vec3::X * (sign * (5.07 + rng.range([-0.02, 0.02])));
                let frame = span(p + d, q + d, 0.015 + rng.range([-0.02, 0.02]));
                let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| frame.to_matrix().transform_vector3(v));
                let half = Vec3::new(0.34, 0.2, p.distance(q) * 0.5 - 0.012);
                crate::dungeon::add_turned_box(&mut self.stone, frame.position, axes, half - Vec3::Y * 0.08, ashlar())?;
            }
        }
        Ok(())
    }

    fn cornice(&mut self, mid: Vec3, rise: f32) -> EngineResult<()> {
        let mut wedge = Mat4::from_translation(mid + Vec3::Y * (SPRING - 2.25));
        wedge.z_axis.y = rise / BAY;
        if rise != 0. {
            let h = rise.abs();
            for k in 0..16 {
                let d = BAY / 16.;
                let offset = ((k as f32 + 0.5) * d - BAY * 0.5) * rise.signum();
                block(
                    &mut self.stone,
                    mid + Vec3::new(0., SPRING - 2.25, offset),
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
        )
    }

    /// The parapet between two shares of a bay, post by post: most of it
    /// whole, some of it down to broken courses.
    fn wall(&mut self, a: Vec3, b: Vec3, [s, t]: [f32; 2], index: usize, sign: f32) -> EngineResult<()> {
        for k in 0..8 {
            let (u, w) = ((k as f32 / 8.).max(s), ((k + 1) as f32 / 8.).min(t));
            if w - u < 0.004 {
                continue;
            }
            let (from, to) = (a.lerp(b, u), a.lerp(b, w));
            let left = storm::standing(index, k, sign);
            if left < 1. {
                let low = (left * 1.3 - 0.2).max(0.12);
                self.rail(from, to, low * 0.5, 0.68, low, ashlar(), true)?;
                let seed = (index * 16 + k * 2) as u64 + (sign > 0.) as u64;
                storm::crumble(&mut self.stone, from, to, sign, left, seed)?;
            } else {
                self.rail(from, to, 0.645, 0.68, 1.29, ashlar(), true)?;
                self.rail(from, to, 1.36, 0.84, 0.14, coping(), false)?;
            }
        }
        Ok(())
    }

    fn parapet_run(
        &mut self,
        a: Vec3,
        b: Vec3,
        index: usize,
        arch: Mat4,
        open: f32,
        sign: f32,
    ) -> EngineResult<()> {
        let d = Vec3::X * (sign * 5.58);
        let start = (index as f32 - REFUGE as f32) * BAY;
        let [lo, hi] = refuge::opening(sign);
        for (s, t) in [(start, lo.min(start + BAY)), (hi.max(start), start + BAY)] {
            if s < t {
                self.wall(a + d, b + d, [(s - start) / BAY, (t - start) / BAY], index, sign)?;
            }
        }
        // Proud of the deck's edge above it.
        self.rail(a + d, b + d, -1.16, 0.9, 0.30, shadow(), false)?;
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
            if (lo..=hi).contains(&(start + BAY * k as f32 / 8.)) {
                continue;
            }
            let base = a.lerp(b, k as f32 / 8.) + d;
            block(
                &mut self.stone,
                base - Vec3::Y * 1.25,
                Vec3::new(0.94, 2.77, 0.69),
                coping(),
            )?;
            // One lamp a bay on either side, never facing each other.
            if k == if sign < 0. { 2 } else { 6 } {
                let light = base + Vec3::Y * 1.52;
                taper(&mut self.trim, light, light + Vec3::Y * 0.14, 0.2, 0.09, rgb(77, 57, 38), 8)?;
                taper(&mut self.trim, light + Vec3::Y * 0.14, light + Vec3::Y * 0.7, 0.07, 0.055, rgb(77, 57, 38), 8)?;
                lantern_house::cage(&mut self.trim, &mut self.glow, light + Vec3::Y * 0.7, 0.74)?;
                if index % 2 == 0 && sign < 0. {
                    self.art
                        .lanterns
                        .push(self.at + light + Vec3::Y * 1.12 + Vec3::X * 0.42);
                }
            }
        }
        Ok(())
    }

    fn pier(&mut self, p: Vec3, bridge: Concord, index: usize) -> EngineResult<()> {
        let bed = Vec3::new(0., -34., p.z);
        let high = p.y - bed.y;
        let size = Vec3::new(10.75, high - 1.6, 2. * PIER);
        block(&mut self.stone, bed, size, ashlar())?;
        self.solid(bed, size);
        let base = Vec3::new(0., -8., p.z);
        // A level pier cap must clear the *lower* edge of the sloped
        // deck, including the first level pier after either approach.
        let s = index as f32 * BAY;
        let lip = bridge.height((s - 3.9).max(0.)).min(bridge.height((s + 3.9).min(LENGTH)));
        let drop = bridge.height(s) - lip;
        for (dy, w, h, z) in [
            (-SPRING - 0.8, 12.2, 0.8, 7.3),
            (-SPRING, 12.6, 0.46, 7.7),
            (-2.2 - drop, 12.8, 1.1, 7.3),
            (-1.1 - drop, 13., 0.97, 7.8), // (ends inside the deck)
        ] {
            block(
                &mut self.stone,
                p + Vec3::Y * dy,
                Vec3::new(w, h, z),
                coping(),
            )?;
        }
        if p.y > SPRING {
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
            let end = if index == REFUGE && sign > 0. { -0.2 } else { 1.6 };
            block(
                &mut self.stone,
                top - Vec3::Y * SPRING,
                Vec3::new(1.11, SPRING + end, 2.65),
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
                lantern_house::raise(self, top, (index * 2) as u64 + (sign > 0.) as u64)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::settlement::solids::SolidBox;
    use crate::towns::{MapTowns, NEAR_M};

    fn sample() -> Concord {
        Concord {
            foot: Vec3::new(10., 15., -4.),
            landing: Vec3::new(10., 22., LENGTH - 4.),
            sea: 0.,
            beacon: Vec3::new(35., 60., 726.),
            temple: Vec3::new(-65., 5., 626.),
        }
    }

    #[test]
    #[ignore = "slow: builds the Outer Isle, the Cinderwick harbour and the Concord road"]
    fn cinderwick_working_port_and_concord_approach() {
        let data = solvane_base::repo::data();
        let land = std::sync::Arc::new(
            crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap(),
        );
        let towns = MapTowns::new(land.clone());
        let town = towns.plan_of("cinderwick").unwrap();
        let mut art = Art::prepare("cinderwick", &town.plan, &land)
            .unwrap()
            .unwrap();
        art.close_gaps(Vec::new(), &land).unwrap();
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
        assert_eq!(towns.concord_road().take_while(|bay| bay.3).count(), BAYS);
        assert!(town.plan.farmland.props.is_empty());
        let bodies = art.bodies().map(|body| match *body {
            Solid::Box { center, half, yaw_deg } => SolidBox {
                center: center.to_array().map(f64::from),
                half: half.to_array().map(f64::from),
                yaw_deg: yaw_deg.into(),
                pitch_deg: 0.,
            },
            _ => unreachable!("bodies are fitted as boxes"),
        });
        let mut cover = art.prepare_cover(Vec::new(), |x, z| {
            span.deck(x, z).unwrap_or_else(|| land.height(x, z))
        });
        cover.sight = crate::space::TownCover::new(art.cover().chain(bodies).collect());
        for dx in [-3.35, 0., 3.35] {
            for reverse in [false, true] {
                let mut y = if reverse { span.landing.y } else { span.foot.y };
                for i in 0..=BAYS * 80 {
                    let dist = i as f32 * 0.5;
                    let x = span.foot.x + dx;
                    let z = span.foot.z + if reverse { LENGTH - dist } else { dist };
                    let deck = span.deck(x, z).unwrap();
                    let at = Vec3::new(x, deck, z);
                    assert!(land.height(x, z) < deck + 0.25, "buried at {at:?}");
                    assert_eq!(towns.restore_floor([x, y, z]), deck);
                    assert!(cover.sight.blocks(at + Vec3::Y * 0.05, at - Vec3::Y * 0.05), "hole at {at:?}");
                    // The fallen mast bars the eastern half. The west stays open.
                    let barred = dx > -1. && storm::LIES.contains(&(z - span.foot.z));
                    assert!(barred || !cover.sight.blocks(at + Vec3::Y * 0.35, at + Vec3::Y * 1.95), "blocked at {at:?}");
                    y = deck;
                }
            }
        }
        // What lives under the road stands on the gallery, not in the sea.
        let strongbox = span.strongbox();
        assert_eq!(towns.camp_floor(strongbox.x, strongbox.z, Some(24.)).unwrap(), span.deck(strongbox.x, strongbox.z).unwrap());
        refuge::check_walk(span, &towns, &cover);
        refuge::walk(span, &towns, &cover, span.gap(), mended::route());
        check_ways(span, &span.walk_map(&art));
    }

    /// Pets and mobs find every way down from the road and never step off its edge.
    fn check_ways(span: Concord, map: &crate::nav::WalkMap) {
        let flat = |p: Vec3| [p.x, p.z];
        let road = |s: f32| Vec3::new(span.foot.x - 2., span.deck(span.foot.x - 2., span.foot.z + s).unwrap(), span.foot.z + s);
        let nest = span.gap() + Vec3::new(14., 24., 59.);
        for (name, from, to) in [
            ("the whole road", road(1.), road(LENGTH - 1.)),
            ("the nest", road(200.), nest),
            ("the strongbox", road(300.), span.strongbox()),
            ("the dial", road(300.), Vec3::from_array(span.dial())),
        ] {
            assert_eq!(map.on_deck(from.to_array()), Some(true));
            for (a, b) in [(from, to), (to, from)] {
                let path = map.path(flat(a), flat(b), 200_000).unwrap_or_else(|| panic!("no way: {name}"));
                let mut at = flat(a);
                for p in path {
                    for i in 0..=40 {
                        let [x, z] = [0, 1].map(|k| at[k] + (p[k] - at[k]) * i as f32 / 40.);
                        assert!(span.deck(x, z).is_some(), "over the edge at {x} {z} on the way: {name}");
                    }
                    at = p;
                }
            }
        }
        // Straight over the rail to the nest is no way, and the sea under it is not on the map.
        assert!(!map.clear(flat(road(219.)), flat(nest)));
        assert_eq!(map.on_deck(nest.with_y(span.sea).to_array()), Some(false));
    }

    #[test]
    fn concord_deck_rises_without_lifting_swimmers() {
        let span = sample();
        for (start, end) in [(span.foot, span.landing), (span.landing, span.foot)] {
            let mut y = start.y;
            let n = BAYS * 80;
            for i in 0..=n {
                let z = start.lerp(end, i as f32 / n as f32).z;
                let deck = span.floor([start.x, y, z]).unwrap();
                assert!((y - deck).abs() < 0.25);
                assert_eq!(span.floor([start.x, 0., z]), None);
                // The fitters' gallery hangs beside the iron span.
                let gallery = mended::FROM as f32 * BAY..=(mended::FROM + 4) as f32 * BAY;
                assert!(gallery.contains(&(z - span.foot.z)) || span.floor([start.x + 19., deck, z]).is_none());
                if (APRON..=LENGTH - APRON).contains(&(z - span.foot.z)) {
                    assert_eq!(deck, CLEARANCE);
                }
                y = deck;
            }
            assert_eq!(y, end.y);
        }
        assert!(span.road().all(|(_, _, width, open)| open && width == HALF * 2.));
        assert!(span.deck(span.foot.x, span.landing.z + 0.1).is_none());
        // No bush in the road at the foot, but the land beside it stays green.
        assert!(span.covers(span.foot.x, span.foot.z + 1., 0.));
        assert!(!span.covers(span.foot.x + 14., span.foot.z + 1., 2.));
    }

    #[test]
    fn concord_streams_from_both_approaches_and_the_pier() {
        let span = sample();
        for (owner, far) in [("solkara", span.foot), ("cinderwick", span.landing)] {
            for p in [far, span.refuge(), far + Vec3::X * 300.] {
                let views = [Vec3::X * 5000., p];
                assert!(span.stream_distance(owner, &views) < NEAR_M);
            }
            assert!(span.stream_distance(owner, &[far + Vec3::Z * 3000.]) > NEAR_M);
        }
        let town = include_str!("../../towns.rs");
        assert!(town.contains("span.floor(feet)") && town.contains("span.deck(x, z)"));
        assert_eq!(town.matches("self.towns.stream_distance(near, k)").count(), 2);
        assert!(!town.contains("concord_abutment") && !town.contains("solkara_landing"));
        assert!(!town.contains("refuge::") && !town.contains("span.height("));
    }
}
