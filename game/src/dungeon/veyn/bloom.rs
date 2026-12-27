//! The warning rises out of the herbs. Ground rings use the host's actual
//! radius, even if a future balance pass changes the size of the beds.
use super::{Host, Site, BEDS};
use crate::land::quad;
use engine::prelude::*;
use solvane_areas::dungeon::HazardPhase;
use std::f32::consts::TAU;

// All radial effects use the same eye-height cover test as the host.
pub(super) fn rim(
    s: Site,
    cover: &super::BuiltCover,
    bed: [f32; 2],
    radius: f32,
) -> EngineResult<PreparedMesh> {
    let mut ring = Mesh::new();

    for j in 0..64 {
        let p = |k: f32, r: f32| {
            let a = (j as f32 + k) * TAU / 64.;
            Vec3::new(a.sin() * r, 0., a.cos() * r)
        };
        if ![0., 1.]
            .into_iter()
            .all(|k| s.spread(cover, bed, p(k, radius)))
        {
            continue;
        }
        let inner = radius - if j % 4 == 0 { 0.20 } else { 0.052 };
        quad(
            &mut ring,
            &Mat4::IDENTITY,
            [
                p(0., radius),
                p(0.93, radius),
                p(0.75, inner),
                p(0.16, inner),
            ],
            Vec3::Y,
            rgb(255, 255, 255),
        )?;
    }
    ring.set_surface_material(SurfaceMaterial {
        emission: 0.055,
        ..SurfaceMaterial::DEFAULT
    });
    Ok(ring.prepare())
}
#[derive(engine_shelf::Keep)]
pub(super) struct Beds(Site, Vec<(PreparedMesh, PreparedMesh)>);
impl Beds {
    pub(super) fn prepare(s: Site, cover: &super::BuiltCover) -> EngineResult<Self> {
        let mut beds = Vec::new();
        for (i, bed) in BEDS.into_iter().enumerate() {
            let mut bells = Mesh::new();
            // Scalloped trumpets of different heights. Petals
            // share one pivot above the leaves so a warning opens all of them.
            for n in 0usize..13 {
                let at = Vec3::new(0.35 * (n as f32 * 2.42).sin(), 0., (n as f32 - 6.) * 0.43);
                let scale = 0.65 + 0.07 * ((n * 5 + i) % 8) as f32;
                let turn = n as f32 * 2.15;
                let bend = Vec3::new(turn.sin(), 0., turn.cos()) * 0.20;
                for k in 0..20 {
                    let profile = |j: i32| {
                        let a = turn + j as f32 * TAU / 20.;
                        let d = Vec3::new(a.sin(), 0., a.cos());
                        let lip = (a * 5. + turn).sin();
                        [
                            at + d * 0.024,
                            at + bend * 0.35 + (d * 0.068 + Vec3::Y * 0.32) * scale,
                            at + bend + (d * 0.194 + Vec3::Y * (0.47 + 0.032 * lip)) * scale,
                            at + bend
                                + (d * (0.246 + 0.024 * lip) + Vec3::Y * (0.44 + 0.053 * lip))
                                    * scale,
                        ]
                    };
                    let (p, q) = (profile(k), profile(k + 1));
                    for j in 0..3 {
                        let face = [p[j], q[j], q[j + 1], p[j + 1]];
                        let normal = (q[j] - p[j]).cross(p[j + 1] - p[j]).normalize();
                        let color = if j == 2 {
                            rgb(246, 202, 131)
                        } else if k % 4 == 0 {
                            rgb(154, 96, 63)
                        } else {
                            rgb(227, 181, 102)
                        };
                        quad(&mut bells, &Mat4::IDENTITY, face, normal, color)?;
                        quad(&mut bells, &Mat4::IDENTITY, face, -normal, color)?;
                    }
                }
            }
            bells.set_surface_material(SurfaceMaterial {
                emission: 0.035,
                ..SurfaceMaterial::DEFAULT
            });
            let ring = rim(s, cover, bed, Host::mist_radius())?;
            beds.push((bells.prepare(), ring));
        }
        Ok(Self(s, beds))
    }
    pub(super) fn spawn(self, world: &mut World, host: &Host) -> EngineResult<Live> {
        let mut flowers = Vec::new();
        for ((bells, ring), [u, v]) in self.1.into_iter().zip(BEDS) {
            let base = self.0.place(u, 1.02, v, 0.);
            let bell = world.place_prepared(bells, base)?;
            let edge = world.place_prepared(ring, self.0.place(u, -0.5, v, 0.))?;
            world.set_casts_shadow(edge, false)?;
            flowers.push(Flower {
                bell,
                edge,
                base,
                state: None,
                lamp: None,
                mist: Vec::with_capacity(6),
            });
        }
        let mut live = Live(flowers);
        live.sync(world, host)?;
        Ok(live)
    }
}
pub(super) struct Live(Vec<Flower>);
#[derive(PartialEq, Clone, Copy)]
enum Stage {
    Rest,
    Swell,
    Vent,
}
/// Mutate only via Live::sync. The host owns both timing and damage.
struct Flower {
    bell: EntityId,
    edge: EntityId,
    base: Place,
    state: Option<Stage>,
    lamp: Option<LampId>,
    mist: Vec<EmitterId>,
}
impl Live {
    pub(super) fn sync(&mut self, world: &mut World, host: &Host) -> EngineResult<()> {
        for (f, id) in self.0.iter_mut().zip(Host::GLASSHOUSE_BEDS) {
            let near = world.camera().eye().distance_squared(f.base.position) < 65. * 65.;
            let phase = if near {
                host.hazard_phase(id).unwrap_or(HazardPhase::Dormant)
            } else {
                HazardPhase::Dormant
            };
            let (stage, power) = match phase {
                HazardPhase::Dormant => (Stage::Rest, 0.),
                HazardPhase::Warning(t) => (Stage::Swell, 0.23 + 0.77 * t),
                HazardPhase::Active(_) => (Stage::Vent, 1.),
            };
            if f.state == Some(stage) && stage != Stage::Swell {
                continue;
            }
            let mut place = f.base.with_stretch(Vec3::new(1., 0.4 + power, 1.));
            place.tint = rgb(27, 73, 78).lerp(rgb(242, 113, 15), power);
            world.set_place(f.bell, place)?;
            if f.state != Some(stage) {
                let mut rim = f.base;
                rim.position.y -= if stage == Stage::Rest { 1.6 } else { 0.962 };
                rim.tint = if stage == Stage::Vent {
                    rgb(255, 97, 46)
                } else {
                    rgb(255, 240, 184)
                };
                world.set_place(f.edge, rim)?;
                world.particles_mut().stop_all(&f.mist);
                f.mist.clear();
                if let Some(l) = f.lamp.take() {
                    world.remove_lamp(l);
                }
                if stage == Stage::Vent {
                    for j in 0..6 {
                        let a = TAU * (j as f32 + 0.5) / 12.;
                        let d = Vec3::new(a.sin(), 0., a.cos());
                        // Favour the aisle. Never emit into the adjacent shop.
                        let inward = if id == Host::GLASSHOUSE_BEDS[0] {
                            1.
                        } else {
                            -1.
                        };
                        let dir = Vec3::new(inward * d.x.abs(), 0., d.z);
                        let d = Quat::from_rotation_y(f.base.yaw_degrees.to_radians()) * dir;
                        let source = f.base.position + d * 1.15 - Vec3::Y * 0.73;
                        let cloud = ParticleEmitter::smoke(source, 1.)
                            .at(source)
                            .with_velocity(d * 0.54 + Vec3::Y * 0.08)
                            .with_spread(Vec3::new(0.64, 0.19, 0.64))
                            .with_color(rgba(216, 152, 49, 56))
                            .with_secondary_color(rgba(159, 123, 51, 10))
                            .with_lifetime(1.48)
                            .with_size(0.73)
                            .with_rate(4.)
                            .with_turbulence(0.21)
                            .with_seed(941 + j);
                        f.mist.push(world.particles_mut().start(cloud)?);
                    }
                }
                f.state = Some(stage);
            }
            if stage != Stage::Rest {
                let lamp = pollen_light(f.base.position, power);
                if let Some(id) = f.lamp {
                    world.set_lamp(id, lamp)?;
                } else {
                    f.lamp = Some(world.add_lamp(lamp)?);
                }
            }
        }
        Ok(())
    }
}

// Light only the flower heads. A long-range shadowed point light costs
// additional cull views even from the far side of the cloister.
fn pollen_light(at: Vec3, power: f32) -> Lamp {
    Lamp::point(at + Vec3::Y * 0.84, rgb(255, 161, 52), power * 1.45, 1.35).shadows(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn warning_light_fades_before_the_wall() {
        let lamp = pollen_light(Vec3::ZERO, 1.);
        assert!(!lamp.shadows);
        for [u, _] in BEDS {
            assert!(lamp.range < (u + 4.).min(5. - u) - 0.30);
        }
    }
}
