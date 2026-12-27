//! Outer Isle trail. Each site keeps its own bounds for culling and shares the
//! port's worker, solids, steam, lights and lifetime. See calibration/outer_isle.
use super::super::bazaar;
use super::{beam, block, brass, copper, drum, iron, patina, valenport, Art};
use crate::land::quad;
use engine::prelude::*;
use solvane_areas::continent::Continent;
use std::f32::consts::TAU;

pub(in crate::towns) mod cove;
mod roost;
pub(super) mod springs;
mod strand;
mod works;

const ROOST: &str = "slag_tooth_roost";
const COVE: &str = "contraband_cove";
const SPRINGS: &str = "penny_springs";
const WORKS: &str = "last_shift";

// Local +Z points south towards the trail. Keep the centre available for
// discovery and restores. Mutate only via build on the town worker.
struct Site<'a> {
    art: &'a mut Art,
    at: Place,
    land: &'a Continent,
    stone: Mesh,
    metal: Mesh,
    oak: Mesh,
    glow: Mesh,
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

impl Site<'_> {
    fn ground(&self, x: f32, z: f32) -> Vec3 {
        let o = self.at.position;
        v(x, self.land.height(o.x + x, o.z + z) - o.y, z)
    }

    fn place(&self, local: Vec3) -> Place {
        Place {
            position: self.at.position + local,
            ..Place::default()
        }
    }

    fn solid(&mut self, base: Vec3, size: Vec3) {
        self.art
            .solid(self.place(base + Vec3::Y * size.y * 0.5), size * 0.5);
    }

    fn lamp(&mut self, hook: Vec3, drop: f32) -> EngineResult<()> {
        let center = hook - Vec3::Y * drop;
        beam(&mut self.metal, hook, center, 0.038, iron())?;
        drum(
            &mut self.glow,
            center,
            Vec3::Y,
            0.154,
            0.395,
            rgb(255, 157, 49),
        )?;
        for s in [-1., 1.] {
            drum(
                &mut self.metal,
                center + Vec3::Y * s * 0.218,
                Vec3::Y,
                0.223,
                0.064,
                brass(),
            )?;
            for t in [-1., 1.] {
                drum(
                    &mut self.metal,
                    center + v(0.117 * s, 0., 0.117 * t),
                    Vec3::Y,
                    0.024,
                    0.44,
                    iron(),
                )?;
            }
        }
        self.art.lanterns.push(self.at.position + center);
        Ok(())
    }

    fn publish(mut self) -> EngineResult<()> {
        if self.stone.face_count() > 0 {
            crate::towns::landmarks::limestone(&mut self.stone)?;
            self.stone.set_growth(Growth {
                moss: 0.61,
                lichen: 0.064,
                stains: 0.86,
            })?;
            self.art.add(self.stone, self.at);
        }
        bazaar::metal(&mut self.metal);
        if self.glow.face_count() > 0 {
            self.glow.set_surface_material(SurfaceMaterial {
                emission: 3.2,
                ..SurfaceMaterial::DEFAULT
            });
            self.metal.append_translated(&self.glow, Vec3::ZERO)?;
        }
        self.art.add(self.metal, self.at);
        valenport::add_oak(self.art, self.oak, self.at)
    }
}

pub(super) fn build(land: &Continent, art: &mut Art) -> EngineResult<()> {
    for pin in &land.map.places {
        let draw = match pin.id.as_str() {
            COVE => cove::build as fn(&mut Site<'_>) -> EngineResult<()>,
            SPRINGS => springs::build,
            ROOST => roost::build,
            WORKS => works::build,
            _ => continue,
        };
        let [x, z] = pin.at;
        art.outpost(|art| {
            let mut site = Site {
                art,
                at: Place::new(x, land.height(x, z), z),
                land,
                stone: Mesh::new(),
                metal: Mesh::new(),
                oak: Mesh::new(),
                glow: Mesh::new(),
            };
            draw(&mut site)?;
            site.publish()
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_base::flat;
    #[test]
    #[ignore = "slow: prepare the Outer Isle terrain and trail solids"]
    fn cinderwick_trail_keeps_the_pins_and_return_lane_open() {
        let data = solvane_base::repo::data();
        let land =
            crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap();
        let town = land
            .map
            .places
            .iter()
            .find(|p| p.id == "cinderwick")
            .unwrap()
            .at;
        let mut art = Art::default();
        build(&land, &mut art).unwrap();
        let cover = crate::space::TownCover::new(art.cover().collect());
        for id in [COVE, SPRINGS, WORKS, ROOST] {
            let [x, z] = land.map.places.iter().find(|p| p.id == id).unwrap().at;
            assert!(flat::dist([x, z], town) + 45. < crate::towns::NEAR_M);
            let foot = |dx, dz| v(x + dx, land.height(x + dx, z + dz), z + dz);
            assert!(
                art.cover()
                    .any(|b| (b.center[0] - x as f64).hypot(b.center[2] - z as f64) < 16.),
                "missing {id}"
            );
            if id == COVE {
                let chest = cove::chest::stands(&land).unwrap();
                let before = chest + Vec3::Z * 1.3;
                assert!(!cover.blocks(before + Vec3::Y * 1.65, chest + Vec3::Y * 1.5), "the chest is shut in");
                assert!(!cover.blocks(before + Vec3::Y * 0.3, before + Vec3::Y * 1.8), "no room before the chest");
            }
            if id == ROOST {
                let [rx, rz] = roost::CENTER;
                let eye = foot(-6., 0.) + Vec3::Y * 1.65;
                let nest = foot(rx, rz) + Vec3::Y * 2.7;
                assert!(
                    !cover.blocks(eye, eye.lerp(nest, 0.79)),
                    "the clutch is hidden from the west"
                );
            }
            for i in -3..=3 {
                for j in 0..=32 {
                    let (u, t) = (i as f32 * 0.5, j as f32 * 0.25);
                    if id == ROOST {
                        let p = foot(-t, u);
                        assert!(
                            !cover.blocks(p + Vec3::Y * 0.15, p + Vec3::Y * 2.4),
                            "west turn at {p:?}"
                        );
                    }
                    let p = if id == COVE { foot(t, u) } else { foot(u, t) };
                    assert!(
                        !cover.blocks(p + Vec3::Y * 0.15, p + Vec3::Y * 2.4),
                        "{id} at {p:?}"
                    );
                }
            }
        }
    }
}
