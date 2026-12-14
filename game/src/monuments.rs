//! The map's built landmarks (a lighthouse, a sheared spire, a snapped
//! pillar, a quarantine wall, a toll bridge's arches) in Engine masonry:
//! planned on the land by `solvane_areas::monuments`, built on the land's
//! loading thread, and spawned whole, with their solids, by the streamed
//! tile that holds their middle (like the bridges).

use crate::land::Looks;
use engine::prelude::*;
use engine::solids::Solid;
use solvane_areas::monuments::{MasonrySpec, MonumentPlan, PlacedPiece, Shape};

/// A monument ready to stream: its middle (which tile spawns it), its
/// textured meshes where they stand, and what stops walkers.
pub struct BuiltMonument {
    pub place: String,
    pub middle: [f32; 2],
    pub meshes: Vec<(Mesh, Place)>,
    pub solids: Vec<Solid>,
    pub lamps: Vec<Lamp>,
    pub fires: Vec<(Vec3, f32)>,
}

fn masonry(spec: &MasonrySpec) -> Masonry {
    let d = Masonry {
        // Few holes: from afar a missing block reads as a dark window.
        missing: 0.004,
        ..Masonry::default()
    };
    Masonry {
        course: spec.course.unwrap_or(d.course),
        block: spec.block.unwrap_or(d.block),
        chipped: spec.chipped.unwrap_or(d.chipped),
        missing: spec.missing.unwrap_or(d.missing),
        ruin: spec.ruin.unwrap_or(d.ruin),
        ..d
    }
}

/// The piece's masonry in its own frame (foot at the origin) and its solids
/// there (centre, half extents, yaw).
pub fn piece_mesh(p: &PlacedPiece) -> EngineResult<(Mesh, Vec<(Place, Vec3)>)> {
    let m = masonry(&p.spec.masonry);
    let seed = p.seed;
    let built = match &p.spec.shape {
        Shape::Tower {
            radius,
            height,
            shear,
        } => Architecture::tower(
            &Tower {
                radius: *radius,
                height: *height,
                shear: shear.as_ref().map(|s| Shear {
                    low: s.low,
                    high: s.high,
                    toward_deg: s.toward_deg,
                    ragged: s.ragged,
                }),
            },
            &m,
            seed,
        )?,
        Shape::Block { size } => {
            let s = Vec3::from(*size);
            let mesh = masonry_box(s, &m, seed)?;
            return Ok((mesh, vec![(Place::new(0.0, s.y * 0.5, 0.0), s * 0.5)]));
        }
        Shape::Arch { size } => {
            let s = Vec3::from(*size);
            let mesh = masonry_arch(s, &m, seed)?;
            // The two jambs stop walkers; the opening stays clear.
            let jamb = (s.x * 0.08).max(0.3);
            let solids = [-1.0f32, 1.0]
                .iter()
                .map(|side| {
                    (
                        Place::new(side * (s.x * 0.5 - jamb * 0.5), s.y * 0.5, 0.0),
                        Vec3::new(jamb * 0.5, s.y * 0.5, s.z * 0.5),
                    )
                })
                .collect();
            return Ok((mesh, solids));
        }
        Shape::Gate {
            size,
            span,
            spring,
            rise,
        } => Architecture::pointed(Vec3::from(*size), *span, *spring, *rise, &m, seed)?,
        Shape::Stair {
            width,
            rise,
            run,
            steps,
        } => Architecture::stair(*width, *rise, *run, *steps, &m, seed)?,
        Shape::Prop { .. } => {
            return Err(EngineError::InvalidValue(
                "a prop is a model, not masonry (monuments::build loads it)".into(),
            ))
        }
    };
    let solids = built.solids().to_vec();
    Ok((built.into_mesh(), solids))
}

/// Where a piece stands: its foot, turn and lean.
fn piece_place(p: &PlacedPiece) -> Place {
    let [x, y, z] = p.foot;
    Place::new(x, y, z)
        .with_yaw_deg(p.yaw_deg)
        .with_pitch_deg(p.spec.tilt_deg[0])
        .with_roll_deg(p.spec.tilt_deg[1])
}

/// Build every planned monument (on the loading thread: masonry is a few
/// thousand blocks a monument).
pub fn build(plan: &MonumentPlan, looks: &Looks) -> EngineResult<Vec<BuiltMonument>> {
    let mut out = vec![];
    for m in &plan.monuments {
        let mut meshes = vec![];
        let mut solids = vec![];
        let mut lamps = vec![];
        for p in &m.pieces {
            if let Shape::Prop { file, size, scale } = &p.spec.shape {
                let place = piece_place(p).with_scale(*scale);
                let root = crate::pockets::props_dir();
                for part in crate::pockets::scene_prop_meshes(&root.join(file), &root, file)? {
                    meshes.push((part, place));
                }
                if p.spec.solid {
                    let half = Vec3::from(*size) * *scale * 0.5;
                    let [x, y, z] = p.foot;
                    let s = Solid::cuboid(Vec3::new(x, y + half.y, z), half, p.yaw_deg);
                    if s.is_valid() {
                        solids.push(s);
                    }
                }
                continue;
            }
            for look in [Some(&p.spec.look), p.spec.far_look.as_ref()]
                .into_iter()
                .flatten()
            {
                if !looks.has(look) {
                    return Err(EngineError::InvalidValue(format!(
                        "monument {}: no stone look '{look}' (land.rs Looks::load)",
                        m.place
                    )));
                }
            }
            let (mesh, local_solids) = piece_mesh(p)?;
            let mut mesh = looks.finish(mesh, &p.spec.look)?;
            if let Some([moss, lichen, stains]) = p.spec.growth {
                mesh.set_growth(Growth {
                    moss,
                    lichen,
                    stains,
                })?;
            }
            let [x, y, z] = p.foot;
            let mut place = piece_place(p);
            if let Some([r, g, b]) = p.spec.tint {
                place = place.with_tint(rgb(r, g, b));
            }
            if p.spec.solid {
                let frame = Place::new(x, y, z).with_yaw_deg(p.yaw_deg).to_matrix();
                for (local, half) in local_solids {
                    let c = frame.transform_point3(local.position);
                    let s = Solid::cuboid(c, half, p.yaw_deg + local.yaw_degrees);
                    if s.is_valid() {
                        solids.push(s);
                    }
                }
            }
            if let Some(l) = p.spec.lamp {
                let [r, g, b] = l.color;
                lamps.push(Lamp::point(
                    Vec3::new(x, y + l.y, z),
                    rgb(r, g, b),
                    l.intensity,
                    l.range_m,
                ));
            }
            meshes.push((mesh, place));
        }
        out.push(BuiltMonument {
            place: m.place.clone(),
            middle: m.at,
            meshes,
            solids,
            lamps,
            fires: m
                .fires
                .iter()
                .map(|(at, size)| (Vec3::from(*at), *size))
                .collect(),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use solvane_areas::monuments::{MonumentsFile, Shape};

    #[test]
    fn every_monument_prop_is_a_model_in_the_game() {
        let path = crate::game_root().join("../data/world/veridia/monuments.json");
        let file: MonumentsFile = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let root = crate::pockets::props_dir();
        for m in &file.monuments {
            for p in &m.pieces {
                if let Shape::Prop { file, .. } = &p.shape {
                    assert!(root.join(file).is_file(), "monument {}: no prop {file}", m.place);
                }
            }
        }
    }
}
