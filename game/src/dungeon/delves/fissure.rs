//! A vent in a dungeon's floor: the stone has burst open in a star of jagged
//! cracks with melt in them, the slabs along them heaved up. It smoulders,
//! brightens and spits sparks as a warning, then throws fire up out of the
//! cracks. All of it follows the host's one hazard clock, so every seat sees
//! the same.
use engine::fx_volumes::{FxVolume, FxVolumeId};
use engine::prelude::*;
use engine::rng::{name_hash, smoothstep};
use solvane_areas::dungeon::HazardPhase;
use solvane_areas::noise::Rng;
use std::f32::consts::TAU;

/// The melt lies so far over the floor, under the edges of the heaved slabs.
const OVER_M: f32 = 0.03;
/// A crack ends where the floor steps up or down by more than this.
const STEP_M: f32 = 0.35;
/// How long a stretch of a crack is between two bends.
const BEND_M: f32 = 0.42;
/// How much of the melt lies open between them.
const OPEN: f32 = 0.7;
/// Metres of a plate of crust in so narrow a crack.
const PLATE_M: f32 = 0.55;
/// How high the fire leaps: as high as it burns (`HazardZone::height_m`).
const LEAP_M: f32 = 2.6;
/// Fire and sparks only while someone is this near.
const NEAR_M: f32 = 60.;

/// One vent, made off the frame thread.
#[derive(engine_shelf::Keep)]
pub struct Fissure {
    id: String,
    center: Vec3,
    radius_m: f32,
    melt: PreparedMesh,
    slabs: PreparedMesh,
    jets: Vec<(Vec3, f32)>,
}

/// A vent while it breaks open.
struct Burst {
    center: Vec3,
    radius_m: f32,
    melt: Mesh,
    slabs: Mesh,
    /// Where fire comes up, from `center`, and how strong there (0..1).
    jets: Vec<(Vec3, f32)>,
}

/// A crack from the middle outwards: where it runs and half its width there.
type Crack = Vec<(Vec3, f32)>;

impl Fissure {
    /// `floor` is the drawn floor's height at x and z, where there is any;
    /// the slabs are broken from `stone`.
    pub fn prepare(id: &str, center: Vec3, radius_m: f32, floor: &dyn Fn(f32, f32) -> Option<f32>, stone: &TextureLayer) -> EngineResult<Self> {
        let Burst { center, melt, mut slabs, jets, .. } = Burst::open(id, center, radius_m, floor)?;
        stone.apply_scaled(&mut slabs, 1.4)?;
        Ok(Self { id: id.into(), center, radius_m, melt: melt.prepare(), slabs: slabs.prepare(), jets })
    }

    /// Into the world, its slabs in the `tint` of the stone round it.
    pub fn place(self, world: &mut World, tint: Color) -> EngineResult<LiveFissure> {
        let c = self.center;
        let mut at = Place::new(c.x, c.y, c.z);
        let skin = world.add_material(crate::volcano::skin(&self.id, 1., [PLATE_M, 0., OPEN]))?;
        let melt = world.place_prepared(self.melt, at)?;
        world.set_custom_material(melt, skin)?;
        at.tint = tint;
        world.place_prepared(self.slabs, at)?;
        let lamp = world.add_lamp(light(c, self.radius_m, HazardPhase::Dormant))?;
        Ok(LiveFissure { id: self.id, center: c, radius_m: self.radius_m, jets: self.jets, skin, lamp, fire: vec![], sparks: vec![], spits: 0 })
    }
}

/// A long crack with melt in it that only glows: nothing leaps out of it and
/// it burns nobody. It runs along `line`, `half` wide to either side, over
/// whatever `floor` there is, and stops at the edge of every circle in `keep`
/// (a vent's own star of cracks). The melt and the slabs along it, in metres
/// about the line's first point.
pub(in crate::dungeon) fn seam(
    line: &[Vec3],
    half: f32,
    keep: &[(Vec3, f32)],
    floor: &dyn Fn(f32, f32) -> Option<f32>,
    rng: &mut Rng,
) -> EngineResult<[Mesh; 2]> {
    let from = line[0];
    let mut f = Burst { center: from, radius_m: half, melt: Mesh::new(), slabs: Mesh::new(), jets: vec![] };
    let mut runs: Vec<Crack> = vec![vec![]];
    let mut bend = 1.;
    for ends in line.windows(2) {
        let way = (ends[1] - ends[0]).with_y(0.);
        let steps = (way.length() / BEND_M).ceil().max(1.) as usize;
        let side = Vec3::Y.cross(way.normalize_or(Vec3::Z));
        for i in 0..steps {
            bend = -bend;
            let p = ends[0] + way * (i as f32 / steps as f32) + side * bend * rng.range([0.05, 0.22]);
            let free = keep.iter().all(|(c, r)| (*c - p).with_y(0.).length() > *r);
            let last = runs.last().and_then(|r| r.last()).map(|(q, _)| q.y);
            match floor(p.x, p.z).filter(|_| free).map(|y| y - from.y) {
                Some(y) if last.is_none_or(|l| (l - y).abs() <= STEP_M) => {
                    let wide = half * rng.range([0.45, 1.3]);
                    runs.last_mut().expect("a run").push((Vec3::new(p.x - from.x, y, p.z - from.z), wide));
                }
                _ => runs.push(vec![]),
            }
        }
    }
    let mut down = 0.;
    for mut crack in runs.into_iter().filter(|r| r.len() > 3) {
        // It closes to nothing at both ends.
        let n = crack.len() - 1;
        for (i, share) in [(0, 0.05), (1, 0.5), (n - 1, 0.5), (n, 0.05)] {
            crack[i].1 *= share;
        }
        f.fill(&crack, down, OVER_M)?;
        down += crack.len() as f32 * BEND_M;
        f.edge(&crack, rng)?;
    }
    Ok([f.melt, f.slabs])
}

impl Burst {
    fn open(id: &str, center: Vec3, radius_m: f32, floor: &dyn Fn(f32, f32) -> Option<f32>) -> EngineResult<Self> {
        let mut rng = Rng::new(name_hash(0xf155, id));
        let low = floor(center.x, center.z).unwrap_or(center.y);
        let center = Vec3::new(center.x, low, center.z);
        let mut f = Self { center, radius_m, melt: Mesh::new(), slabs: Mesh::new(), jets: vec![(Vec3::ZERO, 1.)] };
        let height = |p: Vec3| floor(center.x + p.x, center.z + p.z).map(|y| y - center.y);
        let arms = 5 + (radius_m * 0.5) as usize;
        let hole = 0.26 + 0.06 * radius_m;
        // Shards of two cracks keep off each other.
        let room = (TAU / arms as f32).sin() * 0.36;
        let turn = rng.range([0., TAU]);
        let mid = f.point(Vec3::Y * OVER_M, Vec2::ZERO, [1., 0.])?;
        let mut rim = vec![];
        for k in 0..arms {
            let way = turn + (k as f32 + rng.range([-0.28, 0.28])) * TAU / arms as f32;
            let long = radius_m * rng.range([0.62, 0.95]);
            let half = (0.1 + 0.034 * radius_m) * rng.range([0.8, 1.2]);
            let crack = run(way, [hole, long], half, &height, &mut rng);
            f.fill(&crack, k as f32 * 7.3, OVER_M)?;
            if let Some(&(p, half)) = crack.first() {
                // The pool in the middle reaches to each crack's root, laid
                // out by itself: the cracks run each their own way.
                let side = across(&crack, 0) * half;
                for p in [p - side, p, p + side].map(|p| p + Vec3::Y * OVER_M) {
                    rim.push(f.point(p, Vec2::new(p.x, p.z), [1., 0.35])?);
                }
            }
            f.heave(&crack, room, &mut rng)?;
            if let Some(&(p, _)) = crack.get(crack.len() * 3 / 5) {
                f.jets.push((p, rng.range([0.45, 0.75])));
            }
            f.fork(&crack, way, &height, &mut rng)?;
        }
        for i in 0..rim.len() {
            f.melt.add_triangle(mid, rim[i], rim[(i + 1) % rim.len()])?;
        }
        Ok(f)
    }

    fn point(&mut self, at: Vec3, uv: Vec2, [heat, bank]: [f32; 2]) -> EngineResult<PointId> {
        let p = self.melt.add_point(at)?;
        self.melt.set_point_color(p, Color::rgb01(heat, bank, 0.01)?)?;
        self.melt.set_point_uv(p, [uv.x, uv.y])?;
        Ok(p)
    }

    /// The melt in a crack, `up` over the floor.
    fn fill(&mut self, crack: &Crack, uv_from: f32, up: f32) -> EngineResult<()> {
        let long = crack.len() as f32;
        let mut last: Option<[PointId; 3]> = None;
        let mut down = uv_from;
        for (i, &(p, half)) in crack.iter().enumerate() {
            let side = across(crack, i);
            if i > 0 {
                down += p.distance(crack[i - 1].0);
            }
            let heat = 1. - 0.45 * i as f32 / long;
            let mut to = |k: f32| self.point(p + side * k * half + Vec3::Y * up, Vec2::new(k * half, down), [heat, k.abs()]);
            let row = [to(-1.)?, to(0.)?, to(1.)?];
            if let Some(l) = last {
                for k in 0..2 {
                    self.melt.add_quad(l[k], row[k], row[k + 1], l[k + 1])?;
                }
            }
            last = Some(row);
        }
        Ok(())
    }

    /// The floor broken along a crack: shards whose inner edge the melt has
    /// pushed up while their outer edge still lies in the floor.
    fn heave(&mut self, crack: &Crack, room: f32, rng: &mut Rng) -> EngineResult<()> {
        let far = |p: Vec3| (p.x.hypot(p.z) * room).min(0.62);
        self.break_up(crack, &far, &|i| i as f32 / crack.len() as f32, rng)
    }

    /// The same along a seam: alike from end to end.
    fn edge(&mut self, crack: &Crack, rng: &mut Rng) -> EngineResult<()> {
        self.break_up(crack, &|_| 0.5, &|_| 0.25, rng)
    }

    /// `far` is how far out a shard may reach, `from_middle` how cool it is (0..1).
    fn break_up(&mut self, crack: &Crack, far: &dyn Fn(Vec3) -> f32, from_middle: &dyn Fn(usize) -> f32, rng: &mut Rng) -> EngineResult<()> {
        for i in 1..crack.len() {
            let ((a, wide), (b, thin)) = (crack[i - 1], crack[i]);
            let from_middle = from_middle(i);
            for side in [-1., 1.] {
                if !rng.chance(0.88) {
                    continue;
                }
                let out = Vec3::Y.cross(b - a).normalize_or(Vec3::X) * side;
                let up = rng.range([0.05, 0.16]) * (1.2 - 0.7 * from_middle);
                let far = |p: Vec3, rng: &mut Rng| far(p) * rng.range([0.45, 1.]) + 0.1;
                let gap = (b - a) * rng.range([0.02, 0.07]);
                let (near_a, near_b) = (a + gap + out * wide * 0.8, b - gap + out * thin * 0.8);
                let mid = (a + b) * 0.5;
                let slope = Vec3::Y * 0.025;
                let rim = [
                    near_a + Vec3::Y * up * rng.range([0.7, 1.1]),
                    near_b + Vec3::Y * up * rng.range([0.7, 1.1]),
                    b - gap * 2. + out * (thin + far(b, rng)) - slope,
                    mid + (b - a) * rng.range([-0.2, 0.2]) + out * (wide + 1.15 * far(mid, rng)) - slope,
                    a + gap * 2. + out * (wide + far(a, rng)) - slope,
                ];
                // Scorched towards the middle.
                let shade = (0.2 + 0.26 * from_middle) * rng.range([0.8, 1.2]);
                self.shard(rim, side < 0., Color::rgb01(shade, shade * 0.9, shade * 0.82)?)?;
            }
        }
        Ok(())
    }

    /// A flat piece with this top edge, its sides going down into the floor.
    fn shard(&mut self, mut rim: [Vec3; 5], turned: bool, color: Color) -> EngineResult<()> {
        if turned {
            rim.reverse();
        }
        let m = &mut self.slabs;
        let mut face = |points: &[Vec3]| -> EngineResult<()> {
            let ids = points.iter().map(|&p| {
                let id = m.add_point(p)?;
                m.set_point_color(id, color)?;
                Ok(id)
            });
            let ids = ids.collect::<EngineResult<Vec<_>>>()?;
            for k in 1..ids.len() - 1 {
                m.add_triangle(ids[0], ids[k], ids[k + 1])?;
            }
            Ok(())
        };
        face(&rim)?;
        let deep = Vec3::Y * 0.22;
        for k in 0..rim.len() {
            let (p, q) = (rim[k], rim[(k + 1) % rim.len()]);
            face(&[q, p, p - deep, q - deep])?;
        }
        Ok(())
    }

    /// A thinner crack off to one side, its root under the crack it leaves.
    fn fork(&mut self, crack: &Crack, way: f32, height: &dyn Fn(Vec3) -> Option<f32>, rng: &mut Rng) -> EngineResult<()> {
        if crack.len() < 5 {
            return Ok(());
        }
        let at = 1 + rng.count([1, crack.len() as u32 / 2]) as usize;
        let (from, half) = crack[at.min(crack.len() - 2)];
        let turn = rng.range([0.6, 1.1]) * if rng.chance(0.5) { 1. } else { -1. };
        let long = self.radius_m * rng.range([0.25, 0.4]);
        let off = |p: Vec3| height(from + p).map(|y| y - from.y);
        let mut thin = run(way + turn, [0., long], half * 0.55, &off, rng);
        for (p, _) in &mut thin {
            *p += from;
        }
        self.fill(&thin, 91.7, OVER_M - 0.012)?;
        self.heave(&thin[1..].to_vec(), 0.12, rng)
    }
}

/// A jagged crack along heading `way`, from `ends[0]` to `ends[1]` metres out,
/// `half` wide to either side at first and closing to nothing.
fn run(way: f32, ends: [f32; 2], half: f32, height: &dyn Fn(Vec3) -> Option<f32>, rng: &mut Rng) -> Crack {
    let steps = ((ends[1] - ends[0]) / BEND_M).ceil().max(3.) as usize;
    let toward = |a: f32| Vec3::new(a.sin(), 0., a.cos());
    let mut p = toward(way) * ends[0];
    let mut crack: Crack = vec![];
    for i in 0..=steps {
        let Some(y) = height(p) else { break };
        if crack.last().is_some_and(|(q, _)| (q.y - y).abs() > STEP_M) {
            break;
        }
        let left = 1. - i as f32 / steps as f32;
        crack.push((Vec3::new(p.x, y, p.z), (half * left.powf(0.7) * rng.range([0.7, 1.25])).max(0.006)));
        p += toward(way + rng.range([0.25, 0.6]) * if i % 2 == 0 { 1. } else { -1. }) * BEND_M;
    }
    crack
}

/// Across a crack at its `i`th point, level.
fn across(crack: &Crack, i: usize) -> Vec3 {
    let (a, b) = (crack[i.saturating_sub(1)].0, crack[(i + 1).min(crack.len() - 1)].0);
    Vec3::Y.cross(b - a).normalize_or(Vec3::X)
}

/// How bright the melt shines, and how high the fire stands (0..1).
pub fn fury(phase: HazardPhase) -> (f32, f32) {
    match phase {
        HazardPhase::Dormant => (2.2, 0.),
        HazardPhase::Warning(p) => (2.2 + 5.5 * p * p, 0.),
        HazardPhase::Active(p) => (7.7 + 2.3 * (1. - p), smoothstep(0., 0.1, p) * (1. - smoothstep(0.72, 1., p))),
    }
}

fn light(center: Vec3, radius_m: f32, phase: HazardPhase) -> Lamp {
    let (glow, fire) = fury(phase);
    let color = rgb(255, (84. + 40. * fire) as u8, (22. + 18. * fire) as u8);
    Lamp::point(center + Vec3::Y * (0.7 + 0.9 * fire), color, glow * 0.55 + 7. * fire, radius_m * 4. + 4.).shadows(false)
}

/// A vent in the world.
pub struct LiveFissure {
    pub id: String,
    center: Vec3,
    radius_m: f32,
    jets: Vec<(Vec3, f32)>,
    skin: CustomMaterialId,
    lamp: LampId,
    fire: Vec<FxVolumeId>,
    sparks: Vec<EmitterId>,
    /// 0 nothing flies, 1 a few sparks, 2 a shower.
    spits: u8,
}

impl LiveFissure {
    /// Once a frame. `time` only makes the fire leap.
    pub fn sync(&mut self, world: &mut World, phase: HazardPhase, time: f32) -> EngineResult<()> {
        let (glow, fire) = fury(phase);
        world.set_material_param(self.skin, 0, [glow, PLATE_M, 0., OPEN])?;
        let leap = 1. + 0.14 * (time * 9.1).sin() + 0.09 * (time * 15.7).sin();
        let mut lamp = light(self.center, self.radius_m, phase);
        lamp.intensity *= 1. + (leap - 1.) * fire;
        world.set_lamp(self.lamp, lamp)?;
        let near = world.camera().eye().distance(self.center) < NEAR_M;
        self.burn(world, if near { fire } else { 0. }, time)?;
        let spits = match phase {
            _ if !near => 0,
            HazardPhase::Active(_) => 2,
            HazardPhase::Warning(_) => 1,
            HazardPhase::Dormant => 0,
        };
        if spits != self.spits {
            self.spits = spits;
            world.particles_mut().stop_all(&self.sparks);
            self.sparks.clear();
            for &(at, strong) in self.jets.iter().filter(|_| spits > 0) {
                let up = if spits == 2 { 5.2 } else { 1.8 };
                let sparks = ParticleEmitter::embers(self.center + at, 1.)
                    .with_rate(strong * if spits == 2 { 34. } else { 7. })
                    .with_spread(Vec3::new(0.3, 0.05, 0.3))
                    .with_velocity(Vec3::Y * up * strong)
                    .with_velocity_jitter(Vec3::new(1.1, 1.2, 1.1))
                    .with_lifetime(1.6);
                self.sparks.push(world.particles_mut().start(sparks)?);
            }
        }
        Ok(())
    }

    /// The fire over the cracks, `fire` high.
    fn burn(&mut self, world: &mut World, fire: f32, time: f32) -> EngineResult<()> {
        if fire <= 0.01 {
            for id in self.fire.drain(..) {
                world.fx_volumes_mut().remove(id);
            }
            return Ok(());
        }
        for (i, &(at, strong)) in self.jets.iter().enumerate() {
            let leap = 1. + 0.16 * (time * (7.3 + i as f32) + i as f32 * 2.1).sin();
            let high = LEAP_M * strong * fire * leap;
            let wide = (0.34 + 0.1 * self.radius_m) * strong.sqrt() * (0.5 + 0.5 * fire);
            let flame = FxVolume::fire(self.center + at + Vec3::Y * high * 0.5, wide)
                .capsule(Vec3::NEG_Y, high)
                .taper(0.45)
                .heat(5.)
                .detail(3.5)
                .flow(Vec3::Y * 5.5)
                .erosion(0.6)
                .opacity(fire.min(1.))
                .seed(i as u32 + 1);
            match self.fire.get(i) {
                Some(id) => world.fx_volumes_mut().set(*id, flame)?,
                None => self.fire.push(world.fx_volumes_mut().spawn(flame)?),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn burst(radius_m: f32) -> Burst {
        // A floor that rises a little and ends at a wall 2 m to one side.
        let floor = |x: f32, z: f32| (x < 102.).then_some(5. + 0.05 * (z - 40.));
        Burst::open("vent", Vec3::new(100., 5., 40.), radius_m, &floor).unwrap()
    }

    #[test]
    fn cracks_stay_in_the_burning_circle_and_on_the_floor() {
        for radius_m in [2.65, 4., 5.5] {
            let f = burst(radius_m);
            for p in f.melt.build().positions {
                assert!(p.x.hypot(p.z) < radius_m * 1.05, "{p} runs out of {radius_m} m");
                assert!(p.x < 2.4 && (p.y - 0.05 * p.z).abs() < 0.08, "{p} is off the floor");
            }
            // Nobody trips: the heaved slabs stay under a step's height.
            assert!(f.slabs.build().positions.iter().all(|p| p.y - 0.05 * p.z < 0.28));
            assert!(f.jets.len() > 3 && f.jets.iter().all(|j| j.0.length() < radius_m));
        }
    }

    #[test]
    fn the_melt_faces_up_and_the_slabs_look_out() {
        let f = burst(3.5);
        assert_eq!(engine::inside_out::find(&f.slabs.build()), []);
        let melt = f.melt.build();
        for t in melt.indices.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| melt.positions[i as usize]);
            assert!((b - a).cross(c - a).y > -1e-4, "{a} {b} {c}");
        }
    }

    #[test]
    fn a_seam_lies_on_the_floor_and_keeps_off_the_vents() {
        let line = [Vec3::new(90., 5., 40.), Vec3::new(98., 5., 44.), Vec3::new(110., 5., 40.)];
        let floor = |x: f32, _: f32| (x < 106.).then_some(5.);
        let vent = (Vec3::new(98., 5., 44.), 2.);
        let [melt, slabs] = seam(&line, 0.2, &[vent], &floor, &mut Rng::new(4)).unwrap();
        assert!(melt.face_count() > 40);
        for p in melt.build().positions {
            let p = p + line[0];
            assert!(p.x < 106.4 && (p.y - 5. - OVER_M).abs() < 1e-3, "{p} is off the floor");
            assert!(p.distance(vent.0) > 1.6, "{p} runs into the vent");
        }
        assert_eq!(engine::inside_out::find(&slabs.build()), []);
    }

    #[test]
    fn fire_stands_only_while_it_burns() {
        assert_eq!(fury(HazardPhase::Dormant).1, 0.);
        assert_eq!(fury(HazardPhase::Warning(1.)).1, 0.);
        assert!(fury(HazardPhase::Active(0.4)).1 > 0.99);
        assert!(fury(HazardPhase::Active(1.)).1 < 0.01);
    }
}
