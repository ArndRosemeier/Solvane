//! The glass and floor light both follow the host. A failing ward turns
//! amber and its light fades while the full healing radius remains visible.
use super::{BuiltCover, Host, Site, VOTIVES};
use crate::title::{lathe, Facing};
use engine::prelude::*;
use solvane_areas::dungeon::HazardPhase;

#[derive(engine_shelf::Keep)]
pub(super) struct Wards(Site, Vec<(PreparedMesh, PreparedMesh)>);
impl Wards {
    pub(super) fn prepare(s: Site, cover: &BuiltCover) -> EngineResult<Self> {
        let mut wards = Vec::new();
        for at in VOTIVES {
            let mut glass = lathe(
                &[
                    (0.088, 0.),
                    (0.161, 0.06),
                    (0.17, 0.16),
                    (0.137, 0.221),
                    (0.056, 0.274),
                    (0.056, 0.339),
                    (0.074, 0.35),
                ],
                16,
                rgb(205, 249, 245),
                Facing::Out,
                &|_, _| true,
            )?;
            glass.set_surface_material(SurfaceMaterial {
                emission: 0.018,
                roughness: 0.18,
                ..SurfaceMaterial::DEFAULT
            });
            let rim = super::bloom::rim(s, cover, at, Host::votive_radius())?;
            wards.push((glass.prepare(), rim));
        }
        Ok(Self(s, wards))
    }
    pub(super) fn spawn(self, w: &mut World, host: &Host) -> EngineResult<Live> {
        let mut fixtures = Vec::new();
        for ((glass, rim), [u, v]) in self.1.into_iter().zip(VOTIVES) {
            let at = self.0.place(u, 0.832, v, 0.);
            let vial = w.place_prepared(glass, at)?;
            let ring = w.place_prepared(rim, at)?;
            w.set_casts_shadow(ring, false)?;
            w.set_casts_shadow(vial, false)?;
            fixtures.push(Ward {
                at,
                vial,
                ring,
                light: None,
                previous: None,
            });
        }
        let mut live = Live(fixtures);
        live.sync(w, host)?;
        Ok(live)
    }
}
pub(super) struct Live(Vec<Ward>);
/// Mutate only via Live::sync.
struct Ward {
    at: Place,
    vial: EntityId,
    ring: EntityId,
    light: Option<LampId>,
    previous: Option<HazardPhase>,
}
impl Live {
    pub(super) fn sync(&mut self, w: &mut World, host: &Host) -> EngineResult<()> {
        let nearby = w.camera().eye().distance_squared(self.0[0].at.position) < 80. * 80.;
        let phases = if nearby {
            host.votive_phases()
        } else {
            [HazardPhase::Dormant; 2]
        };
        for (f, phase) in self.0.iter_mut().zip(phases) {
            if f.previous == Some(phase) {
                continue;
            }
            let (colour, power) = match phase {
                HazardPhase::Dormant => (rgb(19, 47, 51), 0.),
                HazardPhase::Warning(t) => (rgb(255, 178, 65), 1. - 0.8 * t),
                HazardPhase::Active(_) => (rgb(67, 255, 237), 1.),
            };
            let mut p = f.at;
            p.tint = colour;
            let mut ring = p;
            ring.position.y -= if power > 0. { 0.775 } else { 1.5 };
            w.set_place(f.ring, ring)?;
            w.set_place(f.vial, p)?;
            if power > 0. {
                let light = Lamp::point(
                    p.position + Vec3::Y * 0.49,
                    colour,
                    2.3 * power,
                    Host::votive_radius(),
                )
                .shadows(false)
                .flicker(0.08);
                if let Some(id) = f.light {
                    w.set_lamp(id, light)?;
                } else {
                    f.light = Some(w.add_lamp(light)?);
                }
            } else if let Some(id) = f.light.take() {
                w.remove_lamp(id);
            }
            f.previous = Some(phase);
        }
        Ok(())
    }
}
