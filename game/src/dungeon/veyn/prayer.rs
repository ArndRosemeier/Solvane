//! The brass circle is always the exact boundary. Slivers on the failing
//! side peel up before the flare, so reading the colour is optional.
use super::{Cloister, Host, Site, RELIQUARY};
use crate::land::quad;
use engine::prelude::*;
use solvane_areas::dungeon::HazardPhase;
use std::f32::consts::TAU;

#[derive(engine_shelf::Keep)]
pub(super) struct Sun {
    at: Place,
    brass: PreparedMesh,
    pieces: [PreparedMesh; 2],
}

fn polar(turn: f32, radius: f32, height: f32) -> Vec3 {
    let (x, z) = (turn * TAU).sin_cos();
    Vec3::new(x * radius, height, z * radius)
}

fn band(m: &mut Mesh, radius: f32, width: f32, count: usize, color: Color) -> EngineResult<()> {
    for k in 0..count {
        let q = |i: f32, r| polar((k as f32 + i) / count as f32, r, 0.);
        quad(
            m,
            &Mat4::IDENTITY,
            [
                q(0., radius - width),
                q(0.96, radius - width),
                q(0.96, radius),
                q(0., radius),
            ],
            Vec3::Y,
            color,
        )?;
    }
    Ok(())
}

impl Sun {
    pub(super) fn prepare(s: Site) -> EngineResult<Self> {
        let [inner, outer] = Host::prayer_radii();
        let mut brass = Mesh::new();
        let gold = rgb(201, 140, 62);
        for r in [inner, outer] {
            band(&mut brass, r, 0.12, 144, gold)?;
            band(&mut brass, r - 0.165, 0.028, 144, rgb(225, 175, 89))?;
        }
        let mut pieces = [Mesh::new(), Mesh::new()];
        for (i, m) in pieces.iter_mut().enumerate() {
            let (lo, hi, n) = if i == 0 {
                (0.25, inner - 0.25, 32)
            } else {
                (inner + 0.15, outer - 0.25, 64)
            };
            let pearl = rgb(245, 246, 232);
            band(m, hi, 0.046, 2 * n, pearl)?;
            band(m, lo, 0.055, 2 * n, pearl)?;
            for k in 0..n {
                // One face of each long lozenge is in shadow. Broken points
                // echo the missing spokes in the nave's suspension.
                let at = (k as f32 + 0.5) / n as f32;
                let half = 0.17 / n as f32;
                let root = lo + 0.12;
                let r = hi
                    - 0.12
                    - match k % 8 {
                        1 | 3 | 5 | 7 => 1.18,
                        6 => 0.54,
                        _ => 0.,
                    };
                let head = polar(at, r, 0.32);
                let tail = polar(at, root, 0.);
                for side in [-1., 1.] {
                    let edge = polar(at + side * half, root + 0.45, 0.);
                    let bevel = polar(at + side * half * 0.25, r - 0.35, 0.22);
                    let dye = if side < 0. { pearl } else { rgb(142, 169, 167) };
                    quad(m, &Mat4::IDENTITY, [tail, edge, bevel, head], Vec3::Y, dye)?;
                }
                let radius = hi + 0.102;
                quad(
                    &mut brass,
                    &Mat4::IDENTITY,
                    [
                        polar(at, radius - 0.024, 0.),
                        polar(at - half, radius, 0.),
                        polar(at, radius + 0.023, 0.),
                        polar(at + half, radius, 0.),
                    ],
                    Vec3::Y,
                    gold,
                )?;
            }
            m.set_surface_material(SurfaceMaterial {
                emission: 0.007,
                roughness: 0.36,
                ..SurfaceMaterial::DEFAULT
            });
        }
        brass.set_surface_material(SurfaceMaterial {
            roughness: 0.49,
            emission: 0.002,
            ..SurfaceMaterial::DEFAULT
        });
        let [u, v] = RELIQUARY;
        Ok(Self {
            at: s.place(u, Cloister::CRYPT_FLOOR + 0.048, v, 0.),
            brass: brass.prepare(),
            pieces: pieces.map(|m| m.prepare()),
        })
    }

    pub(super) fn spawn(self, w: &mut World, host: &Host) -> EngineResult<Live> {
        let [disk, aisle] = self.pieces;
        let brass = w.place_prepared(self.brass, self.at)?;
        w.set_casts_shadow(brass, false)?;
        let ids = [
            w.place_prepared(disk, self.at)?,
            w.place_prepared(aisle, self.at)?,
        ];
        for id in ids {
            w.set_casts_shadow(id, false)?;
        }
        let mut live = Live {
            at: self.at,
            ids,
            shown: [None; 2],
        };
        live.sync(w, host)?;
        Ok(live)
    }
}

/// Mutate only via Live::sync. The host also owns warning timing on guests.
pub(super) struct Live {
    at: Place,
    ids: [EntityId; 2],
    shown: [Option<HazardPhase>; 2],
}

impl Live {
    pub(super) fn sync(&mut self, w: &mut World, host: &Host) -> EngineResult<()> {
        let near = w.camera().eye().distance_squared(self.at.position) < 48. * 48.;
        for (i, id) in Host::PRAYER_RINGS.into_iter().enumerate() {
            let phase = if near {
                host.hazard_phase(id).unwrap_or(HazardPhase::Dormant)
            } else {
                HazardPhase::Dormant
            };
            if self.shown[i] == Some(phase) {
                continue;
            }
            let (tint, lift) = match phase {
                HazardPhase::Dormant => (rgb(24, 126, 118), 0.015),
                HazardPhase::Warning(t) => (
                    rgb(241, 134, 31).lerp(rgb(255, 237, 138), t),
                    0.14 + 0.83 * t * t,
                ),
                HazardPhase::Active(t) => (rgb(255, 67, 25), 1.15 + 0.21 * (t * TAU * 3.).sin()),
            };
            let mut p = self.at.with_stretch(Vec3::new(1., lift, 1.));
            p.tint = tint;
            w.set_place(self.ids[i], p)?;
            self.shown[i] = Some(phase);
        }
        Ok(())
    }
}
