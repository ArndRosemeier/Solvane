//! The room of Winter does not close: snow has blown out of its door, lies
//! along the rails of the bridge and thins on the way to the laboratory. In
//! the room it keeps to the walls, so that the floor stays clear for a fight.
use super::*;

/// Beyond this its flakes are not worth a thought (m).
const FLAKES_M: f32 = super::super::DARK_M;
/// The room breathes out every so often (s).
const BREATH_S: f64 = 8.5;

pub(super) struct Winter {
    cast: Cast,
    door: Vec3,
    fall: Vec<EmitterId>,
    breath: i64,
}

/// Snow as a cloth of heights over the floor; where there is none, no cloth.
struct Snow {
    mesh: Mesh,
    noise: Noise,
}

impl Snow {
    fn n(&self, p: Vec3, size_m: f32) -> f32 {
        self.noise.fbm2(p.x / size_m, p.z / size_m, 4, 2., 0.5)
    }

    /// Lays `high(p)` metres of snow on the floor between `min` and `max`.
    fn lay(&mut self, min: Vec3, max: Vec3, step: f32, high: impl Fn(&Self, Vec3) -> f32) -> EngineResult<()> {
        // It begins under the floor, so its edge is a line and not a step.
        let sunk = 0.012;
        let y = |s: &Self, p: Vec3| {
            let h = high(s, p);
            if h <= 0. { -sunk } else { h * (1. + 0.16 * s.n(p, 0.35)) - sunk }
        };
        let (nx, nz) = (((max.x - min.x) / step) as usize, ((max.z - min.z) / step) as usize);
        let spot = |i: usize, k: usize| vec(min.x + i as f32 * step, min.y, min.z + k as f32 * step);
        let mut row: Vec<Option<_>> = vec![None; (nx + 1) * (nz + 1)];
        for k in 0..nz {
            for i in 0..nx {
                let corners = [(i, k), (i, k + 1), (i + 1, k + 1), (i + 1, k)];
                if corners.iter().all(|&(i, k)| y(self, spot(i, k)) <= -sunk) {
                    continue;
                }
                let mut ids = vec![];
                for (i, k) in corners {
                    let slot = k * (nx + 1) + i;
                    if row[slot].is_none() {
                        let p = spot(i, k);
                        let (h, e) = (y(self, p), 0.05);
                        let slope = |d: Vec3| (y(self, p + d * e) - y(self, p - d * e)) / (2. * e);
                        // Sparkle and small lumps, finer than the cloth.
                        let grit = vec(self.n(p + X * 31., 0.09), 0., self.n(p + Z * 57., 0.09)) * 0.4;
                        let normal = (vec(-slope(X), 1., -slope(Z)) + grit).normalize();
                        let shade = 0.5 + 0.5 * self.n(p, 0.8);
                        let id = self.mesh.add_point(p + Y * h)?;
                        self.mesh.set_point_normal(id, normal)?;
                        self.mesh.set_point_color(id, rgb(206, 222, 240).lerp(rgb(244, 248, 252), shade))?;
                        row[slot] = Some(id);
                    }
                    ids.extend(row[slot]);
                }
                self.mesh.add_quad(ids[0], ids[1], ids[2], ids[3])?;
            }
        }
        Ok(())
    }
}

impl Winter {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let room = &house.decks["winter"];
        let (c, half) = (room.center, room.half);
        let door = c - Z * half.z;
        let mut snow = Snow { mesh: Mesh::new(), noise: Noise::new(1313) };
        // The bridge to the hall of lightning: a drift along each rail, a
        // thin blown sheet between them, all of it thinning.
        let far = house.decks["lightning"].center;
        let wide = 2.52;
        snow.lay(vec(c.x - wide, c.y, far.z + 5.), vec(c.x + wide, c.y, door.z + 0.1), 0.12, |s, p| {
            let left = 1. - smoothstep(3., 27., door.z - p.z);
            let edge = (p.x - c.x).abs();
            let reach = 0.35 + 1.25 * left + 0.5 * s.n(p, 2.6);
            let heap = smoothstep(wide - reach, wide + 0.15, edge);
            let blown = smoothstep(0.12, 0.5, s.n(vec(p.x * 2.2, 0., p.z * 0.6), 1.7) + 0.5 * left - 0.22);
            left * (0.46 * heap * (1. + 0.5 * s.n(p, 1.3)) + 0.035 * blown) - 0.004
        })?;
        // On past the lightning toward the laboratory only traces are left.
        let work = &house.decks["laboratory"];
        let (from, to) = (work.center.x + work.half.x, far.x - 5.);
        snow.lay(vec(from, far.y, far.z - wide), vec(to, far.y, far.z + wide), 0.12, |s, p| {
            let left = 0.5 * (1. - smoothstep(0., 22., to - p.x));
            let edge = (p.z - far.z).abs();
            let heap = smoothstep(wide - 0.5 - 0.7 * s.n(p, 2.1), wide + 0.1, edge);
            left * 0.26 * heap * (0.7 + 0.8 * s.n(p, 1.1)) - 0.006
        })?;
        // In the room: against the walls and in the corners.
        let inner = half - vec(0.55, 0., 0.55);
        let walls = |s: &Snow, p: Vec3| {
            let d = p - c;
            let wall = (inner.x - d.x.abs()).min(inner.z - d.z.abs());
            // The doorway is trodden down to its two corners.
            let way = smoothstep(1.3, 3.4, d.x.abs()).max(smoothstep(-inner.z + 4., -inner.z + 7., d.z));
            let deep = 2.3 + 1.5 * s.n(p, 4.);
            way * 0.8 * (1. - smoothstep(0., deep, wall)).powf(1.5) * (0.85 + 0.9 * s.n(p, 2.4)) - 0.006
        };
        let strip = 4.2;
        let (lo, hi) = (c - inner, c + inner);
        snow.lay(vec(lo.x, c.y, lo.z), vec(hi.x, c.y, lo.z + strip), 0.17, walls)?;
        snow.lay(vec(lo.x, c.y, hi.z - strip), vec(hi.x, c.y, hi.z), 0.17, walls)?;
        for x in [lo.x, hi.x - strip] {
            snow.lay(vec(x, c.y, lo.z + strip), vec(x + strip, c.y, hi.z - strip), 0.17, walls)?;
        }
        let mut mesh = snow.mesh;
        mesh.set_surface_material(SurfaceMaterial { roughness: 0.82, ..Default::default() });
        let mut cast = Cast::default();
        cast.add(mesh.prepare(), at(house.origin));
        Ok(Self { cast, door: house.origin + door, fall: vec![], breath: 0 })
    }

    /// What is in the air, while somebody is near enough to see it.
    fn air(&self) -> [ParticleEmitter; 3] {
        let white = rgb(240, 246, 252);
        let flake = |p: Vec3| {
            ParticleEmitter::new(p)
                .with_silhouette(ParticleSilhouette::SoftOrb)
                .with_blend(ParticleBlend::Alpha)
                .with_shape(ParticleShape::Sphere)
                .with_velocity_jitter(vec(0.4, 0.25, 0.4))
                .with_turbulence(0.6)
                .with_size_variation(0.5)
                .with_color(white.with_alpha(0.95))
                .with_secondary_color(white.with_alpha(0.7))
                .with_lighting(1.)
        };
        [
            // Out of the door and down the bridge.
            flake(self.door + vec(0., 2.6, -7.)).with_spread(vec(2.6, 1.6, 8.)).with_velocity(vec(0.1, -0.42, -0.9)).with_rate(70.).with_lifetime(5.).with_size(0.03),
            // In the room, thin: nothing that hides who waits there.
            flake(self.door + vec(0., 5., 17.)).with_spread(vec(14., 2.5, 14.)).with_velocity(vec(0.1, -0.7, 0.)).with_rate(90.).with_lifetime(6.).with_size(0.028),
            // Loose snow that runs along the floor of the bridge.
            flake(self.door + vec(0., 0.16, -5.))
                .with_silhouette(ParticleSilhouette::Puff)
                .with_spread(vec(2.2, 0.08, 5.))
                .with_velocity(vec(0., 0.02, -1.9))
                .with_color(white.with_alpha(0.16))
                .with_secondary_color(white.with_alpha(0.))
                .with_rate(9.)
                .with_lifetime(3.2)
                .with_size(0.5),
        ]
    }
}

impl Part for Winter {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        self.cast.enter(world, 1)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        let near = self.door.distance(see.eye) < FLAKES_M;
        if near && self.fall.is_empty() {
            for emitter in self.air() {
                self.fall.push(world.particles_mut().start(emitter)?);
            }
        }
        if !near {
            for id in self.fall.drain(..) {
                world.particles_mut().stop(id)?;
            }
            return Ok(());
        }
        let n = see.now.seconds.div_euclid(BREATH_S) as i64;
        if n != self.breath {
            self.breath = n;
            let mist = rgb(226, 238, 250);
            world.particles_mut().burst(
                ParticleEmitter::new(self.door + vec(0., 1.1, -0.3))
                    .with_silhouette(ParticleSilhouette::Puff)
                    .with_blend(ParticleBlend::Alpha)
                    .with_shape(ParticleShape::Sphere)
                    .with_spread(vec(1.3, 0.8, 0.2))
                    .with_velocity(vec(0., 0.05, -1.7))
                    .with_velocity_jitter(vec(0.35, 0.2, 0.6))
                    .with_drag(0.55)
                    .with_burst_count(14)
                    .with_lifetime(3.4)
                    .with_size(0.75)
                    .with_color(mist.with_alpha(0.2))
                    .with_secondary_color(mist.with_alpha(0.))
                    .with_lighting(1.),
            )?;
        }
        Ok(())
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        Some(self.cast.all().collect())
    }

    fn leave(&mut self, world: &mut World) {
        world.particles_mut().stop_all(&self.fall);
        self.fall.clear();
        self.cast.leave(world);
    }
}
