//! All placement uses the same survey as the host. Distant regions are
//! static batches. Only kelp and the two columns of air move near a diver.
use super::*;
use std::collections::BTreeMap;
use std::f32::consts::TAU;

pub(super) struct Trail {
    models: Vec<(Batch, f32)>,
    solids: Vec<(Place, Vec3)>,
    ribbons: Vec<Batch>,
    air: Vec<Vec3>,
    bubble: PreparedMesh,
}

fn stand(p: Vec3) -> Place {
    Place::new(p.x, p.y, p.z)
}

impl Trail {
    pub(super) fn prepare(c: &Continent) -> EngineResult<Self> {
        let land = Expedition::survey(c).map_err(EngineError::InvalidValue)?;
        let [x, z] = SHED;
        let mut models = Vec::new();
        let mut air = Vec::new();
        let mut add = |mesh: Mesh, at: Vec3, range: f32| {
            models.push((
                Batch {
                    mesh: mesh.prepare(),
                    places: vec![stand(at)],
                },
                range,
            ))
        };
        add(divers::shed()?, Vec3::new(x, c.height(x, z), z), 155.);
        let mut small = BTreeMap::<&str, Vec<Place>>::new();
        for m in &land.0 {
            let at = m.bed;
            match m.find.kind.as_str() {
                "echo" => continue, // Shared pull, new sound after the repair.
                "bell" => {
                    add(quarter::belfry()?, at, 86.);
                    add(quarter::street()?, at, 86.);
                }
                "dome" => {
                    add(divers::dome(m.find.id == "coast/lease")?, at, 68.);
                    air.push(at);
                }
                _ if m.find.id == "coast/wreck" => add(divers::wreck()?, at, 165.),
                kind => {
                    let key = curios::shape(&m.find.id, kind);
                    small.entry(key).or_default().push(stand(at));
                }
            }
        }
        for (kind, places) in small {
            let model = if kind == "hatch" {
                quarter::hatch()?
            } else {
                curios::model(kind)?
            };
            models.push((
                Batch {
                    mesh: model.prepare(),
                    places,
                },
                45.,
            ));
        }
        let mut rng = Rng::new(7243);
        let mut ribbons = Vec::new();
        let mut fans = Vec::new();
        for seed in 1..=4 {
            let mut places = Vec::new();
            for side in [-1., 1.] {
                for i in 0..15 {
                    let z = 3847. + i as f32 * 2.15 + rng.range([-0.6, 0.6]);
                    let x = -1740. - (z - 3864.) * 0.23 + side * rng.range([2.5, 9.]);
                    if land
                        .0
                        .iter()
                        .any(|m| (m.bed.x - x).hypot(m.bed.z - z) < 1.4)
                    {
                        continue;
                    }
                    let y = c.height(x, z);
                    let scale = rng.range([0.6, 1.18]).min((-y - 0.42) / 3.);
                    if scale > 0.42 {
                        places.push(
                            Place::new(x, y, z)
                                .with_scale(scale)
                                .with_yaw_deg(rng.range([-31., 31.])),
                        );
                    }
                }
            }
            ribbons.push(Batch {
                mesh: kelp::model(seed)?.prepare(),
                places,
            });
        }
        for i in 0..32 {
            let a = i as f32 * TAU / 32.;
            let r = rng.range([13.4, 15.2]);
            let (x, z) = (-1750. + r * a.sin(), 3970. + r * a.cos());
            if (x + 1750.).abs() < 2. && z < 3970. {
                continue;
            }
            fans.push(
                Place::new(x, c.height(x, z), z)
                    .with_yaw_deg(a.to_degrees())
                    .with_scale(rng.range([0.65, 1.15])),
            );
        }
        models.push((
            Batch {
                mesh: kelp::fan()?.prepare(),
                places: fans,
            },
            65.,
        ));
        let bubble = Mesh::ball(Vec3::ZERO, 0.038, rgb(159, 225, 230))?.prepare();
        Ok(Self {
            models,
            solids: land.1.into_iter().flat_map(|(_, walls)| walls).collect(),
            ribbons,
            air,
            bubble,
        })
    }

    pub(super) fn spawn(self, w: &mut World) -> EngineResult<Motion> {
        for (at, half) in self.solids {
            w.add_collider_box(at, half)?;
        }
        for (batch, range) in self.models {
            instance(w, batch.mesh, &batch.places, range)?;
        }
        let mut ribbons = Vec::new();
        for b in self.ribbons {
            ribbons.push((instance(w, b.mesh, &b.places, 53.)?, b.places));
        }
        Ok(Motion {
            ribbons,
            air: self.air,
            bubbles: instance(w, self.bubble, &[], 38.)?,
            time: 0.,
            elapsed: 0.,
        })
    }
}

pub(super) struct Motion {
    ribbons: Vec<(LodId, Vec<Place>)>,
    bubbles: LodId,
    air: Vec<Vec3>,
    time: f32,
    elapsed: f32,
}

impl Motion {
    pub(super) fn update(&mut self, world: &mut World, focus: Vec3, dt: f32) -> EngineResult<()> {
        if (focus.z - 3855.).abs() > 91. || (focus.x + 1740.).abs() > 72. {
            return Ok(());
        }
        self.elapsed += dt;
        if self.elapsed < 0.05 {
            return Ok(());
        }
        self.time += std::mem::take(&mut self.elapsed).min(0.15);
        for (id, patch) in &mut self.ribbons {
            for tuft in patch.iter_mut() {
                tuft.roll_degrees =
                    5. * (self.time * 1.12 + tuft.position.x * 0.27 + tuft.position.z * 0.33).sin();
            }
            world.set_lod_places(*id, patch)?;
        }
        let mut bubbles = Vec::with_capacity(36);
        for p in &self.air {
            for i in 0..18 {
                let t = (self.time * 0.42 + i as f32 / 18.).fract();
                let a = t * 4. + i as f32 * 2.4;
                let pos = Vec3::new(
                    p.x + 0.28 * a.cos(),
                    (p.y + 2.35) * (1. - t),
                    p.z + 0.28 * a.sin(),
                );
                bubbles.push(stand(pos).with_scale(0.6 + 0.7 * t));
            }
        }
        world.set_lod_places(self.bubbles, &bubbles)
    }
}
