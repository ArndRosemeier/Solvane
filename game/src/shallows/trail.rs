//! All placement uses the same survey as the host. Distant regions are
//! static batches. Only the two columns of air move near a diver. The kelp
//! swings by its own surface (`skin::blades`).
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

/// The drowned street's goods: each file once, with its places.
fn wares(goods: Vec<quarter::ruins::Prop>) -> EngineResult<Vec<(Mesh, Vec<Place>, f32)>> {
    let root = crate::pockets::props_dir();
    let mut files = BTreeMap::<&str, (Vec<Place>, f32)>::new();
    for p in goods {
        let file = files.entry(p.file).or_insert((vec![], p.range));
        file.0.push(p.place);
    }
    let mut out = vec![];
    for (file, (places, range)) in files {
        if file.starts_with("statues/") {
            let mut mesh = crate::material_assets::mesh(root.join(file), &root)?;
            crate::towns::landmarks::limestone(&mut mesh)?;
            mesh.set_growth(Growth { moss: 0.7, lichen: 0.6, stains: 1. })?;
            out.push((mesh, places, range));
            continue;
        }
        for part in crate::material_assets::scene(&root.join(file), &root)?.parts {
            out.push((part, places.clone(), range));
        }
    }
    Ok(out)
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
        let mut goods = Vec::new();
        let mut price = Vec::new();
        let mut small = BTreeMap::<&str, Vec<Place>>::new();
        for m in &land.0 {
            let at = m.bed;
            match m.find.kind.as_str() {
                "echo" => continue, // Shared pull, new sound after the repair.
                "bell" => {
                    add(quarter::belfry()?, at, 86.);
                    add(quarter::street()?, at, 86.);
                    add(quarter::ruins::masonry(&|x, z| c.height(x, z), at)?, at, 86.);
                    goods.extend(quarter::ruins::props(&|x, z| c.height(x, z), at));
                    let land = |x, z| c.drawn_height(x, z);
                    let [x, z] = quarter::toll::at(m.find.at);
                    let toll = Vec3::new(x, land(x, z), z);
                    add(quarter::toll::gate(&land, toll)?, toll, 86.);
                    goods.push(quarter::toll::strongbox(&land, toll));
                    price = quarter::toll::price(&land, toll)?;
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
        for (model, places, range) in wares(goods)? {
            models.push((Batch { mesh: model.prepare(), places }, range));
        }
        for (line, at) in price {
            models.push((Batch { mesh: line.prepare(), places: vec![at] }, 32.));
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
                mesh: skin::blades(kelp::model(seed)?, 2.9, 0.42)?.prepare(),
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
                mesh: skin::coral(kelp::fan()?)?.prepare(),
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
        for b in self.ribbons {
            instance(w, b.mesh, &b.places, 53.)?;
        }
        Ok(Motion {
            air: self.air,
            bubbles: instance(w, self.bubble, &[], 38.)?,
            time: 0.,
        })
    }
}

pub(super) struct Motion {
    bubbles: LodId,
    air: Vec<Vec3>,
    time: f32,
}

impl Motion {
    pub(super) fn update(&mut self, world: &mut World, focus: Vec3, dt: f32) -> EngineResult<()> {
        if (focus.z - 3855.).abs() > 91. || (focus.x + 1740.).abs() > 72. {
            return Ok(());
        }
        self.time += dt.min(0.15);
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
