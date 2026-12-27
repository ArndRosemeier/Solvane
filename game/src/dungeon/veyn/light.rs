//! The caretaker's oil run and cracked sun. The radius and the whole sequence,
//! including a join halfway through the warning, come from the installed pyre.
use super::{Site, CENTER, PYRE};
use crate::host::Host;
use crate::land::quad;
use crate::towns::landmarks::beam;
use engine::prelude::*;
use std::f32::consts::TAU;

const TAPER: Vec3 = Vec3::new(super::TAPER[0], 0., super::TAPER[1]);
pub(super) const BOWL: Vec3 = Vec3::new(CENTER[0] + 2.4, 0., CENTER[1]);

fn radial(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0., a.sin())
}

// Turn a broken profile in narrow panels. Keeping the inside in the same
// profile gives the rolled lip its thickness when seen from above.
fn turn(m: &mut Mesh, origin: Vec3, profile: &[(f32, f32)], metal: Color) -> EngineResult<()> {
    for i in 0..32 {
        let a = radial(TAU * i as f32 / 32.);
        let b = radial(TAU * (i + 1) as f32 / 32.);
        let tone = metal.lerp(rgb(41, 49, 44), ((i * 13) % 17) as f32 * 0.014);
        for pair in profile.windows(2) {
            let ((r, y), (s, z)) = (pair[0], pair[1]);
            let p = |dir: Vec3, r: f32, h: f32| origin + dir * r + Vec3::Y * h;
            let n = (a + b).normalize() * (z - y) - Vec3::Y * (s - r);
            quad(
                m,
                &Mat4::IDENTITY,
                [p(a, r, y), p(b, r, y), p(b, s, z), p(a, s, z)],
                n,
                tone,
            )?;
        }
    }
    Ok(())
}

fn ironwork() -> EngineResult<PreparedMesh> {
    let iron = rgb(68, 59, 54);
    let gold = rgb(179, 144, 78);
    let mut m = Mesh::default();
    turn(
        &mut m,
        BOWL,
        &[
            (0.01, 0.38),
            (0.37, 0.38),
            (0.62, 0.45),
            (0.86, 0.66),
            (1., 0.86),
            (0.95, 0.89),
            (0.77, 0.68),
            (0.55, 0.52),
            (0.01, 0.52),
        ],
        iron,
    )?;
    for (r, h) in [(0.51, 0.28), (0.88, 0.67), (1.025, 0.90)] {
        turn(
            &mut m,
            BOWL,
            &[
                (r - 0.09, h - 0.025),
                (r, h - 0.025),
                (r, h + 0.02),
                (r - 0.02, h + 0.04),
                (r - 0.09, h + 0.04),
                (r - 0.09, h - 0.025),
            ],
            if h > 0.8 { gold } else { iron },
        )?;
    }
    for i in 0..24 {
        let d = radial(TAU * i as f32 / 24.);
        let p = |r: f32, h: f32| BOWL + d * r + Vec3::Y * h;
        m.add_box(p(0.95, 0.78), [0.057; 3], gold)?;
        if i % 4 == 0 {
            let strap = [
                p(0.96, 0.19),
                p(1., 0.11),
                p(0.94, 0.062),
                p(0.79, 0.083),
                p(0.64, 0.25),
                p(0.65, 0.44),
                p(0.89, 0.68),
            ];
            for pair in strap.windows(2) {
                beam(&mut m, pair[0], pair[1], 0.085, iron)?;
            }
            beam(&mut m, p(0.5, 0.28), p(0.64, 0.28), 0.065, gold)?;
            // The ends lean together just above the rolled lip. Keep a
            // dark outline between the fuel and the brass in daylight.
            let tip = p(0.06, 1.07 + (i % 3) as f32 * 0.053);
            let foot = p(0.61, 0.70);
            beam(&mut m, foot, tip, 0.14, rgb(54, 41, 31))?;
            let split = d * 0.068 + Vec3::Y * 0.027;
            beam(
                &mut m,
                foot.lerp(tip, 0.26) + split,
                tip + split,
                0.016,
                rgb(144, 95, 51),
            )?;
        }
    }
    turn(
        &mut m,
        TAPER,
        &[
            (0.31, 0.022),
            (0.31, 0.095),
            (0.19, 0.13),
            (0.09, 0.24),
            (0.054, 0.66),
            (0.13, 0.78),
            (0.24, 0.84),
            (0.24, 0.90),
            (0.19, 0.87),
            (0.01, 0.87),
        ],
        gold,
    )?;
    turn(
        &mut m,
        TAPER,
        &[(0.082, 0.865), (0.075, 1.18), (0.005, 1.19)],
        rgb(248, 221, 158),
    )?;
    for x in [-0.09, 0.09] {
        let offset = Vec3::new(x, 0.094, 0.);
        beam(&mut m, TAPER + offset, BOWL + offset, 0.042, gold)?;
    }
    beam(
        &mut m,
        TAPER + Vec3::Y * 0.005,
        BOWL + Vec3::Y * 0.005,
        0.145,
        rgb(44, 32, 28),
    )?;
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.47,
        metallic: 0.62,
        ..SurfaceMaterial::METAL
    });
    Ok(m.prepare())
}

// All radii are fractions of the damaging footprint. Slivers of the underlying
// paving show through the open joints and chipped edges of alternating rays.
fn sun(site: Site, cover: &super::BuiltCover) -> EngineResult<Vec<PreparedMesh>> {
    let mut courses = Vec::new();
    for (lo, hi) in [
        (0.008, 0.227),
        (0.23, 0.39),
        (0.393, 0.59),
        (0.593, 0.78),
        (0.783, 1.),
    ] {
        let mut m = Mesh::default();
        for i in 0..48 {
            let a = TAU * i as f32 / 48.;
            if !site.spread(cover, CENTER, radial(a) * hi * Host::ash_radius()) {
                continue;
            }
            let age = ((i * 19) % 23) as f32 / 23.;
            let face = rgb(252, 211, 125).lerp(rgb(166, 109, 45), age * 0.7);
            let mut tile = |r: f32, s: f32, x: f32, y: f32, w: f32, z: f32, c| {
                let p = |rad: f32, t: f32| radial(a + t) * rad + Vec3::Y * 0.055;
                quad(
                    &mut m,
                    &Mat4::IDENTITY,
                    [p(r, x), p(s, y), p(s, z), p(r, w)],
                    Vec3::Y,
                    c,
                )
            };
            if lo < 0.39 || hi == 1. {
                let start = if hi == 1. { 0.931 } else { lo };
                tile(
                    start,
                    hi - 0.026,
                    -0.061,
                    -0.062,
                    0.061 - 0.011 * age,
                    0.061,
                    if lo == 0.23 { rgb(152, 134, 102) } else { face },
                )?;
                tile(hi - 0.023, hi, -0.063, -0.063, 0.063, 0.063, face)?;
            }
            if lo > 0.39 {
                let tip: f32 = if i % 2 == 0 {
                    0.928
                } else {
                    0.70 - 0.085 * age
                };
                if tip <= lo {
                    continue;
                }
                let end = tip.min(hi);
                let width = |r: f32| 0.003 + 0.056 * (tip - r) / (tip - 0.393);
                let (l, h) = (width(lo), width(end));
                tile(lo, end, -l, -h, 0., 0., face)?;
                tile(lo, end, 0., 0., l, h, rgb(145, 90, 42))?;
            }
        }
        m.set_surface_material(SurfaceMaterial {
            roughness: 0.51,
            metallic: 0.35,
            emission: 0.11,
            ..SurfaceMaterial::DEFAULT
        });
        courses.push(m.prepare());
    }
    Ok(courses)
}

#[derive(engine_shelf::Keep)]
pub(super) struct Light {
    site: Site,
    metal: PreparedMesh,
    sun: Vec<PreparedMesh>,
}

impl Light {
    pub(super) fn prepare(site: Site, cover: &super::BuiltCover) -> EngineResult<Self> {
        Ok(Self {
            site,
            metal: ironwork()?,
            sun: sun(site, cover)?,
        })
    }

    pub(super) fn spawn(self, world: &mut World, host: &Host) -> EngineResult<Fire> {
        let site = self.site;
        let radius = host.pyre_radius(PYRE);
        world.place_prepared(self.metal, site.place(0., 0., 0., 0.))?;
        let place = site
            .place(CENTER[0], 0., CENTER[1], 0.)
            .with_stretch(Vec3::new(radius, 1., radius));
        let mut courses = Vec::new();
        for mesh in self.sun {
            let id = world.place_prepared(mesh, place)?;
            world.set_casts_shadow(id, false)?;
            courses.push(id);
        }
        let mut fire = Fire {
            site,
            place,
            courses,
            phase: None,
            clear: 0.,
            emitters: Vec::with_capacity(2),
            ash: Vec::with_capacity(8),
            lamp: None,
            wick: None,
        };
        fire.sync(world, host, 0.)?;
        Ok(fire)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Cold,
    Fuse,
    Burning,
    Dying,
}

// Fraction of the oil run traversed, then fraction of the sun swept clear.
// The two short ignition beats fit even a shortened safe interval.
fn display(left: f32, total: f32, warning: f32) -> (Phase, f32, f32) {
    if left <= 0. {
        return (Phase::Cold, 0., 0.);
    }
    if left <= warning {
        return (Phase::Dying, 1., left / warning);
    }
    let beat = 0.62_f32.min((total - warning) * 0.45);
    let elapsed = (total - left).max(0.);
    if elapsed < beat {
        return (Phase::Fuse, elapsed / beat, 0.);
    }
    (Phase::Burning, 1., ((elapsed - beat) / beat).min(1.))
}

/// Mutate only via Fire::sync. No local countdown or persistent world lamp.
pub(super) struct Fire {
    site: Site,
    place: Place,
    courses: Vec<EntityId>,
    phase: Option<Phase>,
    clear: f32,
    emitters: Vec<EmitterId>,
    ash: Vec<EmitterId>,
    lamp: Option<LampId>,
    wick: Option<(LampId, EmitterId)>,
}

impl Fire {
    pub(super) fn sync(&mut self, world: &mut World, host: &Host, _dt: f32) -> EngineResult<()> {
        let center = self.place.position;
        // A little hysteresis avoids restarting the wick on the range boundary.
        let range = if self.phase.is_some() { 87. } else { 74. };
        if world.camera().eye().distance_squared(center) > range * range {
            if let Some((id, e)) = self.wick.take() {
                world.remove_lamp(id);
                world.particles_mut().stop_all(&[e]);
                self.extinguish(world);
                self.phase = None;
            }
            return Ok(());
        }
        let wick = self.site.point(TAPER.x, 1.21, TAPER.z);
        if self.wick.is_none() {
            let lamp = world.add_lamp(
                Lamp::point(wick, rgb(255, 215, 144), 0.86, 2.9)
                    .flicker(0.12)
                    .shadows(false),
            )?;
            let flame = world.particles_mut().start(
                ParticleEmitter::flames(wick, 0.16)
                    .with_silhouette(ParticleSilhouette::Flame)
                    .with_lifetime(0.31)
                    .with_emissive_intensity(1.35),
            )?;
            self.wick = Some((lamp, flame));
        }

        let (phase, path, clear) = display(
            host.pyre_remaining(PYRE),
            host.pyre_duration(PYRE),
            host.pyre_warning(PYRE),
        );
        let changed = self.phase != Some(phase);
        if !changed && clear == self.clear && phase != Phase::Fuse {
            return Ok(());
        }
        if changed || clear != self.clear {
            self.clear = clear;
            let count = self.courses.len() as f32;
            for (i, &id) in self.courses.iter().enumerate() {
                let t = (clear * count - i as f32).clamp(0., 1.);
                let mut p = self.place;
                p.tint = rgb(76, 84, 86).lerp(rgb(255, 255, 255), t);
                world.set_place(id, p)?;
            }
        }

        let bowl = self.site.point(BOWL.x, 0.91, BOWL.z);
        let fire = if phase == Phase::Fuse {
            let pos = TAPER.lerp(BOWL, path);
            self.site.point(pos.x, 0.13 + 0.78 * path.powi(10), pos.z)
        } else {
            bowl
        };
        let lamp = Lamp::point(
            fire + Vec3::Y * 0.32,
            rgb(255, 182, 91),
            if phase == Phase::Fuse {
                2.4
            } else {
                0.85 + 3.35 * clear
            },
            5.4,
        )
        .flicker(0.16)
        .shadows(false);

        if changed {
            self.extinguish(world);
            if phase != Phase::Cold {
                let size = match phase {
                    Phase::Burning => 0.79,
                    Phase::Dying => 0.41,
                    _ => 0.34,
                };
                self.lamp = Some(world.add_lamp(lamp)?);
                // Slender tongues leave gaps to the candles beyond the bowl.
                // Match the fuse, blaze and warning to the same host phase.
                let flame = ParticleEmitter::flames(fire, size)
                    .with_silhouette(ParticleSilhouette::Flame)
                    .with_rate(45. * size)
                    .with_size(0.245 * size)
                    .with_lifetime(0.59)
                    .with_color(rgba(255, 186, 66, 156))
                    .with_secondary_color(rgba(246, 78, 19, 62))
                    .with_emissive_intensity(1.34);
                self.emitters.push(world.particles_mut().start(flame)?);
                if phase != Phase::Fuse {
                    self.emitters.push(
                        world.particles_mut().start(
                            ParticleEmitter::embers(fire, size).with_emissive_intensity(2.5),
                        )?,
                    );
                }
            }
            self.phase = Some(phase);
        } else {
            if phase == Phase::Fuse {
                world
                    .particles_mut()
                    .set_emitter_position(self.emitters[0], fire)?;
            }
            if let Some(id) = self.lamp {
                world.set_lamp(id, lamp)?;
            }
        }
        if matches!(phase, Phase::Cold | Phase::Dying) {
            self.drift(world, center, host.pyre_radius(PYRE), clear)?;
        }
        Ok(())
    }

    fn extinguish(&mut self, world: &mut World) {
        world.particles_mut().stop_all(&self.emitters);
        self.emitters.clear();
        world.particles_mut().stop_all(&self.ash);
        self.ash.clear();
        if let Some(id) = self.lamp.take() {
            world.remove_lamp(id);
        }
    }

    fn drift(
        &mut self,
        world: &mut World,
        center: Vec3,
        radius: f32,
        clear: f32,
    ) -> EngineResult<()> {
        // Alternate streams hold the dangerous perimeter while their neighbours
        // curl through the rays towards the hub as the last flame gutters.
        for i in 0..8 {
            let d = radial(TAU * i as f32 / 8.);
            let wind = Vec3::Y.cross(d);
            let at = center
                + Vec3::Y * 0.27
                + d * radius
                    * (if i % 2 == 0 {
                        0.81
                    } else {
                        0.19 + 0.62 * clear
                    });
            if let Some(&id) = self.ash.get(i) {
                if i % 2 != 0 {
                    world.particles_mut().set_emitter_position(id, at)?;
                }
                continue;
            }
            let gust = ParticleEmitter::smoke(at, 1.)
                .at(at)
                .with_spread(Vec3::new(0.79, 0.16, 0.79))
                .with_color(rgba(185, 180, 167, 105))
                .with_secondary_color(rgba(87, 86, 86, 60))
                .with_velocity(wind * 1.6 + Vec3::Y * 0.14)
                .with_acceleration(-d * 0.68)
                .with_turbulence(0.35)
                .with_size(0.79)
                .with_rate(4.)
                .with_lifetime(1.55)
                .with_seed(1729 + i as u32);
            self.ash.push(world.particles_mut().start(gust)?);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn late_arrival_sees_oil_flame_then_the_returning_ash() {
        let at = |t| display(t, 14., 3.);
        assert_eq!(at(14.), (Phase::Fuse, 0., 0.));
        assert_eq!(at(8.), (Phase::Burning, 1., 1.));
        assert_eq!(at(3.), (Phase::Dying, 1., 1.));
        assert_eq!(at(1.5), (Phase::Dying, 1., 0.5));
        assert_eq!(at(0.), (Phase::Cold, 0., 0.));
    }
}
