//! What the towns' machinery is built of: one bench for all materials, gears
//! that mesh, whistles, gauges, lanterns, and the courses their moving parts
//! run by the world's clock ([`Moment`]).
use super::{bazaar::pipe, Art, Moment, Motion};
use crate::dungeon::landmarks::forms::{beam, boss, hoop, lathe, turned};
use crate::dungeon::landmarks::{hewn, pale_stone};
use engine::mesh::MapBytes;
use engine::prelude::*;
use engine::texgen::{layer, MedievalLayer};
use solvane_areas::noise::Rng;
use std::f32::consts::{PI, TAU};
use std::sync::{Arc, OnceLock};

/// How long a tooth is on every gear here, for its pitch circle's radius per
/// tooth: gears of one module mesh.
const MODULE: f32 = 0.034;

pub(super) fn brass() -> Color {
    rgb(255, 222, 164)
}
pub(super) fn copper() -> Color {
    rgb(232, 140, 92)
}
pub(super) fn iron() -> Color {
    rgb(92, 88, 90)
}
pub(super) fn verdigris() -> Color {
    rgb(126, 200, 176)
}
const FIRE: (u8, u8, u8) = (255, 122, 38);

/// Everything one machine is made of, sorted by surface.
pub(super) struct Bench {
    pub stone: Mesh,
    /// Worn brass in its own colours.
    pub brass: Mesh,
    /// Copper, iron and verdigris: painted by the point.
    pub alloy: Mesh,
    /// Timber that lies.
    pub oak: Mesh,
    /// Timber that stands: its grain runs upwards.
    pub posts: Mesh,
    /// Coal and ore, painted by the point.
    pub coal: Mesh,
    /// Rope, leather and sacking, painted by the point.
    pub rope: Mesh,
    /// Lamp glass and embers.
    pub lit: Mesh,
    pub rng: Rng,
}

impl Bench {
    pub fn new(seed: u64) -> Self {
        let m = Mesh::new;
        Self {
            stone: m(),
            brass: m(),
            alloy: m(),
            oak: m(),
            posts: m(),
            coal: m(),
            rope: m(),
            lit: m(),
            rng: Rng::new(seed),
        }
    }

    pub fn publish(
        mut self,
        art: &mut Art,
        at: Place,
        stone: &str,
        tile_m: f32,
    ) -> EngineResult<()> {
        hewn::stone_of(stone, tile_m, &mut self.stone)?;
        super::valenport::add_oak(art, std::mem::take(&mut self.oak), at)?;
        for mesh in self.finished()? {
            art.add(mesh, at);
        }
        Ok(())
    }

    /// The same for a machine that moves as one piece. It has no stone.
    pub fn publish_moving(mut self, art: &mut Art, at: Place, motion: Motion) -> EngineResult<()> {
        let mut oak = std::mem::take(&mut self.oak);
        if oak.face_count() > 0 {
            layer(MedievalLayer::Oak).apply_triplanar(&mut oak)?;
            art.animate(oak, at, motion);
        }
        for mesh in self.finished()? {
            art.animate(mesh, at, motion);
        }
        Ok(())
    }

    /// Everything but the lying timber, each in its surface.
    fn finished(mut self) -> EngineResult<impl Iterator<Item = Mesh>> {
        worn_brass(&mut self.brass)?;
        dyed_metal(&mut self.alloy)?;
        if self.coal.face_count() > 0 {
            pale_stone()?.apply_triplanar(&mut self.coal)?;
        }
        if self.rope.face_count() > 0 {
            crate::dungeon::landmarks::pale_cloth()?.apply_triplanar(&mut self.rope)?;
        }
        self.lit.set_surface_material(SurfaceMaterial {
            emission: 3.,
            ..SurfaceMaterial::DEFAULT
        });
        if self.posts.face_count() > 0 {
            self.posts.set_surface_material(SurfaceMaterial {
                roughness: 1.,
                ..SurfaceMaterial::DEFAULT
            });
            standing_oak()?.apply_triplanar(&mut self.posts)?;
        }
        let all = [
            self.posts, self.stone, self.brass, self.alloy, self.coal, self.rope, self.lit,
        ];
        Ok(all.into_iter().filter(|m| m.face_count() > 0))
    }

    /// A squared timber from `a` to `b`, its grain along it.
    pub fn timber(&mut self, a: Vec3, b: Vec3, size: f32, dye: Color) -> EngineResult<()> {
        let d = (b - a).normalize();
        beam(
            if d.y.abs() > 0.7 {
                &mut self.posts
            } else {
                &mut self.oak
            },
            a,
            b,
            size,
            dye,
        )
    }

    /// Rivets in a ring round the upright through `p`.
    pub fn rivets(&mut self, p: Vec3, r: f32, n: usize, size: f32) -> EngineResult<()> {
        for i in 0..n {
            let (s, c) = (TAU * (i as f32 + 0.5) / n as f32).sin_cos();
            boss(&mut self.brass, p + Vec3::new(c, 0., s) * r, size, brass())?;
        }
        Ok(())
    }

    /// A lantern whose glass is centred on `p`, lighting what is round it.
    pub fn lantern(&mut self, art: &mut Art, at: Place, p: Vec3) -> EngineResult<()> {
        art.lanterns.push(at.to_matrix().transform_point3(p));
        self.lantern_shape(p)
    }

    /// The same without a lamp of its own, for rows of them.
    pub fn lantern_shape(&mut self, p: Vec3) -> EngineResult<()> {
        let b = |m: &mut Mesh, y: f32, prof: &[(f32, f32, f32)]| {
            lathe(m, p + Vec3::Y * y, [Vec3::Y, Vec3::X], prof, 12, |_| {
                brass()
            })
        };
        b(
            &mut self.brass,
            -0.25,
            &[
                (0., 0.05, 0.),
                (0.03, 0.15, 0.),
                (0.07, 0.15, 0.),
                (0.1, 0.11, 0.),
            ],
        )?;
        b(
            &mut self.brass,
            0.16,
            &[
                (0., 0.13, 0.),
                (0.03, 0.18, 0.),
                (0.06, 0.17, 0.),
                (0.16, 0.07, 0.),
                (0.24, 0.06, 0.),
                (0.27, 0.02, 0.),
            ],
        )?;
        turned(
            &mut self.lit,
            p - Vec3::Y * 0.17,
            [(0., 0.06, 0.), (0.12, 0.085, 0.), (0.34, 0.05, 0.)],
            10,
            rgb(255, 190, 96),
        )?;
        for i in 0..6 {
            let (s, c) = (TAU * i as f32 / 6.).sin_cos();
            let q = p + Vec3::new(c, 0., s) * 0.118;
            beam(
                &mut self.alloy,
                q - Vec3::Y * 0.17,
                q + Vec3::Y * 0.18,
                0.018,
                iron(),
            )?;
        }
        hoop(
            &mut self.brass,
            p + Vec3::Y * 0.44,
            Vec3::X,
            Vec3::Y,
            0.05,
            0.016,
            brass(),
        )
    }

    /// A round gauge on a wall whose outside is `out`; its needle moves with `course`.
    pub fn gauge(
        &mut self,
        art: &mut Art,
        at: Place,
        p: Vec3,
        out: Vec3,
        r: f32,
    ) -> EngineResult<()> {
        let side = Vec3::Y.cross(out).normalize();
        lathe(
            &mut self.brass,
            p,
            [out, side],
            &[
                (-0.12, r * 0.5, 0.),
                (0., r * 0.98, 0.),
                (0.07, r * 1.1, 0.),
                (0.1, r * 1.04, 0.),
                (0.1, r * 0.9, 0.),
                (0.075, r * 0.89, 0.),
            ],
            28,
            |_| brass(),
        )?;
        lathe(
            &mut self.stone,
            p,
            [out, side],
            &[(0.02, r * 0.88, 0.), (0.082, r * 0.88, 0.)],
            28,
            |_| rgb(252, 244, 222),
        )?;
        for i in 0..=10 {
            let a = (i as f32 - 5.) * 0.46;
            let n = Vec3::Y * a.cos() + side * a.sin();
            let foot = p + out * 0.088;
            let dye = if i > 7 {
                rgb(176, 40, 24)
            } else {
                rgb(36, 28, 26)
            };
            beam(
                &mut self.alloy,
                foot + n * r * 0.62,
                foot + n * r * 0.8,
                r * 0.06,
                dye,
            )?;
        }
        let mut needle = Mesh::new();
        beam(
            &mut needle,
            Vec3::Y * -0.2 * r,
            Vec3::Y * 0.68 * r,
            r * 0.07,
            rgb(140, 26, 18),
        )?;
        boss(&mut needle, Vec3::ZERO, r * 0.1, brass())?;
        let spot = facing(at, p + out * 0.1, out);
        art.animate(needle, spot, Motion::Timed(pressure, 0.));
        Ok(())
    }

    /// A steam whistle standing on `foot`, `tall` metres high, with a pipe's
    /// cap at its foot. Returns its mouth.
    pub fn whistle(&mut self, foot: Vec3, tall: f32) -> EngineResult<Vec3> {
        let r = 0.05 + tall * 0.085;
        turned(
            &mut self.brass,
            foot,
            [
                (0., r * 1.5, 0.),
                (0.05, r * 1.5, 0.),
                (0.07, r * 0.7, 0.),
                (0.14, r * 0.7, 0.),
                (0.17, r * 1.25, 0.),
                (0.22, r * 1.25, 0.),
                (0.25, r * 0.6, 0.),
            ],
            16,
            brass(),
        )?;
        let bell = foot + Vec3::Y * 0.31;
        turned(
            &mut self.brass,
            bell,
            [
                (0., r, 0.),
                (tall * 0.62, r, 0.),
                (tall * 0.66, r * 1.12, 0.),
                (tall * 0.7, r * 1.12, 0.),
                (tall * 0.8, r * 0.55, 0.),
                (tall * 0.86, r * 0.2, 0.),
            ],
            16,
            brass(),
        )?;
        for i in 0..4 {
            let (s, c) = (TAU * i as f32 / 4.).sin_cos();
            let q = foot + Vec3::new(c, 0., s) * r * 0.5;
            beam(
                &mut self.alloy,
                q + Vec3::Y * 0.2,
                q + Vec3::Y * 0.36,
                0.02,
                iron(),
            )?;
        }
        Ok(foot + Vec3::Y * 0.29)
    }

    /// A pipe through `path`, with a knuckle at every bend.
    pub fn run(&mut self, path: &[Vec3], r: f32, dye: Color) -> EngineResult<()> {
        for pair in path.windows(2) {
            pipe(&mut self.alloy, pair[0], pair[1], r, dye)?;
        }
        for &p in &path[1..path.len() - 1] {
            boss(&mut self.brass, p, r * 1.45, brass())?;
        }
        Ok(())
    }

    /// A heap of broken lumps on the ground round `p`.
    pub fn heap(
        &mut self,
        p: Vec3,
        r: f32,
        high: f32,
        lump: f32,
        dyes: &[Color],
    ) -> EngineResult<()> {
        let n = ((r / lump).powi(2) * 5.) as usize;
        for i in 0..n {
            let (a, d) = (self.rng.range([0., TAU]), self.rng.f32().sqrt());
            let y = high * (1. - d).powf(0.8) * self.rng.range([0.55, 1.]);
            let c = p + Vec3::new(a.cos() * d * r, y + lump * 0.2, a.sin() * d * r);
            let h = Vec3::new(
                self.rng.range([0.6, 1.2]),
                self.rng.range([0.45, 0.9]),
                self.rng.range([0.6, 1.2]),
            ) * lump
                * 0.5;
            let axes = hewn::axes(self.rng.range([0., 360.]));
            let dye = dyes[i % dyes.len()];
            let dress = hewn::Dress {
                chip_m: lump * 0.35,
                worn: 0.8,
            };
            hewn::block(&mut self.coal, c, axes, h, dye, dress, &mut self.rng)?;
        }
        Ok(())
    }
}

/// Worn brass, tarnish and all.
pub(super) fn worn_brass(m: &mut Mesh) -> EngineResult<()> {
    if m.face_count() == 0 {
        return Ok(());
    }
    static KEPT: OnceLock<Arc<TextureLayer>> = OnceLock::new();
    m.set_surface_material(BARE_METAL);
    metal(&KEPT, "aged_brass", 0.9)?.apply_triplanar(m)
}

const BARE_METAL: SurfaceMaterial = SurfaceMaterial {
    roughness: 1.,
    metallic: 1.,
    ..SurfaceMaterial::DEFAULT
};

/// A photographed set as metal: the sets know no metal of their own. Where the
/// photograph is bright the metal is bare and shines, in the dark hollows it is
/// tarnished and dull.
fn metal(
    kept: &OnceLock<Arc<TextureLayer>>,
    set: &str,
    tile_m: f32,
) -> EngineResult<Arc<TextureLayer>> {
    if let Some(kept) = kept.get() {
        return Ok(kept.clone());
    }
    let mut layer = crate::material_assets::layer(crate::land::textures_dir().join(set), tile_m)?;
    let mut orm = layer.orm.texels().to_vec();
    for (o, a) in orm
        .chunks_exact_mut(4)
        .zip(layer.albedo.texels().chunks_exact(4))
    {
        let light = (f32::from(a[0]) + f32::from(a[1])) / 510.;
        let bare = solvane_areas::noise::smoothstep(0.3, 0.62, light);
        o[1] = (255. * (0.68 - 0.36 * bare)) as u8;
        o[2] = (255. * (0.45 + 0.5 * bare)) as u8;
    }
    layer.orm = orm.into();
    layer.normal_scale *= 0.4;
    Ok(kept.get_or_init(|| Arc::new(layer)).clone())
}

/// The oak of the towns, turned by a quarter: a triplanar map runs its grain
/// level on every upright face.
fn standing_oak() -> EngineResult<Arc<TextureLayer>> {
    static KEPT: OnceLock<Arc<TextureLayer>> = OnceLock::new();
    if let Some(kept) = KEPT.get() {
        return Ok(kept.clone());
    }
    let mut layer = (*layer(MedievalLayer::Oak)).clone();
    let side = layer.size as usize;
    let turned = |map: &MapBytes| {
        let old = map.texels();
        let mut new = vec![0; old.len()];
        for (i, texel) in new.chunks_exact_mut(4).enumerate() {
            let from = ((i % side) * side + i / side) * 4;
            texel.copy_from_slice(&old[from..from + 4]);
        }
        new
    };
    let mut normal = turned(&layer.normal);
    for n in normal.chunks_exact_mut(4) {
        (n[0], n[1]) = (255 - n[1], 255 - n[0]);
    }
    (layer.albedo, layer.orm) = (turned(&layer.albedo).into(), turned(&layer.orm).into());
    layer.normal = normal.into();
    Ok(KEPT.get_or_init(|| Arc::new(layer)).clone())
}

/// Beaten metal in the colours of its points.
pub(super) fn dyed_metal(m: &mut Mesh) -> EngineResult<()> {
    if m.face_count() == 0 {
        return Ok(());
    }
    static KEPT: OnceLock<Arc<TextureLayer>> = OnceLock::new();
    m.set_surface_material(BARE_METAL);
    metal(&KEPT, "relic_bronze", 1.1)?.apply_triplanar(m)
}

/// `p` of the machine at `at`, turned so that its front looks along `out`.
pub(super) fn facing(at: Place, p: Vec3, out: Vec3) -> Place {
    Place {
        position: at.to_matrix().transform_point3(p),
        yaw_degrees: at.yaw_degrees + solvane_base::flat::yaw_of(out),
        ..at
    }
}

/// The light of a fire behind iron, by day and by night.
pub(super) fn embers(at: Vec3) -> Lamp {
    Lamp::point(at, rgb(FIRE.0, FIRE.1, FIRE.2), 1.3, 4.5).flicker(0.3)
}

/// Steam from a valve: a thin, quick plume that opens as it rises.
pub(super) fn steam(at: Vec3, size: f32, up: Vec3) -> ParticleEmitter {
    ParticleEmitter::smoke(at, size)
        .with_velocity(up)
        .with_color(rgba(246, 242, 236, 190))
        .with_secondary_color(rgba(214, 216, 226, 40))
        .with_lifetime(2.4)
        .with_lighting(0.45)
        .with_emissive_intensity(1.25)
        .with_seed((at.x * 91. + at.z * 37. + at.y * 11.).abs() as u32)
}

/// A spoked gear about Z with its pitch circle at [`radius`].
pub(super) fn gear(teeth: usize, thick: f32, dye: Color) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let r = radius(teeth);
    let (root, tip) = (r - MODULE * 1.15, r + MODULE * 0.95);
    let inner = (r * 0.8).min(root - 0.03);
    // Each tooth: root, flank, tip, tip, flank, as a share of the pitch.
    let shape = [
        (0.02, root),
        (0.27, root),
        (0.37, tip),
        (0.63, tip),
        (0.73, root),
    ];
    let outline: Vec<Vec3> = (0..teeth)
        .flat_map(|t| shape.map(|(f, r)| round(TAU * (t as f32 + f - 0.5) / teeth as f32) * r))
        .collect();
    let hole: Vec<Vec3> = outline.iter().map(|p| p.normalize() * inner).collect();
    let half = Vec3::Z * thick * 0.5;
    let n = outline.len();
    let mut quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| -> EngineResult<()> {
        let ids = [a, b, c, d].map(|p| m.add_point(p));
        let [a, b, c, d] = ids;
        let ids = [a?, b?, c?, d?];
        for id in ids {
            m.set_point_color(id, dye)?;
        }
        m.add_quad(ids[0], ids[1], ids[2], ids[3])
    };
    for i in 0..n {
        let j = (i + 1) % n;
        let (a, b, c, d) = (outline[i], outline[j], hole[j], hole[i]);
        quad(a + half, b + half, c + half, d + half)?;
        quad(b - half, a - half, d - half, c - half)?;
        quad(a - half, b - half, b + half, a + half)?;
        quad(d + half, c + half, c - half, d - half)?;
    }
    let spokes = if teeth > 28 { 6 } else { 4 };
    for i in 0..spokes {
        let d = round(TAU * i as f32 / spokes as f32);
        beam(
            &mut m,
            d * 0.03,
            d * (inner + 0.012),
            (thick * 0.78).min(0.055),
            dye,
        )?;
    }
    let hub = r * 0.16 + 0.02;
    lathe(
        &mut m,
        -half * 1.5,
        [Vec3::Z, Vec3::X],
        &[
            (0., hub * 0.8, 0.),
            (thick * 0.3, hub, 0.),
            (thick * 1.2, hub, 0.),
            (thick * 1.5, hub * 0.8, 0.),
        ],
        14,
        |_| dye,
    )?;
    Ok(m)
}

fn round(a: f32) -> Vec3 {
    Vec3::new(a.cos(), a.sin(), 0.)
}

pub(super) fn radius(teeth: usize) -> f32 {
    teeth as f32 * MODULE * 0.5
}

/// Gears on arbors along Z that drive each other, each tooth in its gap.
pub(super) struct Train {
    /// Middle, teeth, the angle its first tooth stands at, degrees a second.
    pub wheels: Vec<(Vec3, usize, f32, f32)>,
}

impl Train {
    pub fn new(first: Vec3, teeth: usize, rate: f32) -> Self {
        Self {
            wheels: vec![(first, teeth, 0., rate)],
        }
    }

    /// A gear driven by wheel `by`, standing off it at `angle` degrees.
    pub fn drive(&mut self, by: usize, teeth: usize, angle: f32) {
        let (p, n, stands, rate) = self.wheels[by];
        let a = angle.to_radians();
        let at = p + round(a) * (radius(n) + radius(teeth));
        let (one, two) = (TAU / n as f32, TAU / teeth as f32);
        // At the touching point one has a tooth where the other has a gap.
        let phase = (a - stands.to_radians()) / one;
        let mine = a + PI - two * (0.5 - phase);
        self.wheels.push((
            at,
            teeth,
            mine.to_degrees(),
            -rate * n as f32 / teeth as f32,
        ));
    }

    /// A gear fast on the same arbor as wheel `on`, `dz` further out.
    pub fn ride(&mut self, on: usize, teeth: usize, dz: f32) {
        let (p, _, _, rate) = self.wheels[on];
        self.wheels.push((p + Vec3::Z * dz, teeth, 0., rate));
    }

    pub fn install(&self, art: &mut Art, at: Place, thick: f32) -> EngineResult<()> {
        for &(p, teeth, stands, rate) in &self.wheels {
            let mut m = gear(teeth, thick, brass())?;
            worn_brass(&mut m)?;
            let mut spot = facing(at, p, Vec3::Z);
            spot.roll_degrees = stands;
            art.animate(m, spot, Motion::Timed(turning, rate));
        }
        Ok(())
    }
}

/// Turns about its own Z, so many degrees a second.
pub(super) fn turning(mut at: Place, now: Moment, rate: f32) -> Place {
    at.roll_degrees += (now.seconds * f64::from(rate)).rem_euclid(360.) as f32;
    at
}

/// Turns about the upright, once in so many seconds.
pub(super) fn turning_round(mut at: Place, now: Moment, turn_s: f32) -> Place {
    at.yaw_degrees += 360. * now.cycle(f64::from(turn_s));
    at
}

/// A clock's hand that goes round once in so many hours, seen from its front.
pub(super) fn hand(mut at: Place, now: Moment, hours: f32) -> Place {
    at.roll_degrees -= 360. * now.round(f64::from(hours));
    at
}

/// A pendulum of one second a beat, so many degrees to each side.
pub(super) fn swinging(mut at: Place, now: Moment, reach: f32) -> Place {
    at.roll_degrees += reach * (now.cycle(2.) * TAU).sin();
    at
}

/// The needle of a gauge: the pressure climbs all hour and is spent on the
/// whistle.
fn pressure(mut at: Place, now: Moment, _: f32) -> Place {
    let gone = now.round(1.);
    let spent = 1. - (gone / 0.055).min(1.);
    let tremble = (now.cycle(0.43) * TAU).sin() * 1.6;
    at.roll_degrees -= -115. + 200. * gone.max(spent) + tremble;
    at
}

/// A weather vane: it swings slowly with a wind that never quite settles.
pub(super) fn veering(mut at: Place, now: Moment, _: f32) -> Place {
    let wave = |period: f64| (now.cycle(period) * TAU).sin();
    at.yaw_degrees += 24. * wave(41.) + 11. * wave(17.3) + 3. * wave(5.1);
    at
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gears_of_a_train_stand_tooth_in_gap_all_the_time() {
        let mut t = Train::new(Vec3::ZERO, 32, 12.);
        t.drive(0, 16, 40.);
        t.drive(1, 24, -75.);
        for (one, two) in [(0, 1), (1, 2)] {
            for s in [0., 3.7, 41.] {
                let share = |w: usize, towards: f32| {
                    let (_, teeth, stands, rate) = t.wheels[w];
                    ((towards - stands - rate * s) / (360. / teeth as f32)).rem_euclid(1.)
                };
                let d = t.wheels[two].0 - t.wheels[one].0;
                let a = d.y.atan2(d.x).to_degrees();
                // Mirrored at the touching point: the shares add up to a half.
                let sum = (share(one, a) + share(two, a + 180.)).rem_euclid(1.);
                assert!(
                    (sum - 0.5).abs() < 0.01,
                    "wheels {one} and {two} after {s} s: {sum}"
                );
            }
        }
    }

    #[test]
    fn hands_show_the_hour_and_the_needle_drops_with_the_whistle() {
        let at = |hours| Moment {
            hours,
            seconds: 0.,
            ..Moment::default()
        };
        let hour = |h| hand(Place::default(), at(h), 12.).roll_degrees;
        assert_eq!((hour(3.), hour(18.)), (-90., -180.));
        let needle = |h| -pressure(Place::default(), at(h), 0.).roll_degrees;
        assert!(needle(9.95) > needle(9.2) && needle(9.2) > needle(9.07));
        assert!(needle(10.001) > 70., "full when the whistle opens");
    }
}
