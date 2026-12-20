//! Tivik uses the scavenger's sitting pose and the same grip as its tool.
//! Only the gallery instance trades its blade for a writing feather.
use super::*;

const GRIP: &str = "cleaver";

pub(super) struct Keeper {
    body: AnimatedModel,
    pen: PreparedMesh,
}

impl Keeper {
    pub(super) fn prepare() -> EngineResult<Self> {
        let mut body = AnimatedModel::load(
            crate::game_root().join("assets/creatures/creature_goblin_scavenger.glb"),
        )?;
        let grip = body
            .skeleton
            .joint_index(GRIP)
            .ok_or_else(|| EngineError::InvalidValue("Missing historian's tool joint".into()))?
            as u16;
        // The hand has small secondary weights on the tool. Keep the handle
        // and every triangle that touches a hand-dominated vertex.
        for mesh in &mut body.meshes {
            let on_blade = |i: &u32| {
                let i = *i as usize;
                mesh.joints[i]
                    .iter()
                    .zip(mesh.weights[i])
                    .any(|(&joint, w)| joint == grip && w > 0.5)
            };
            mesh.indices = mesh
                .indices
                .chunks_exact(3)
                .filter(|tri| !tri.iter().all(on_blade))
                .flatten()
                .copied()
                .collect();
        }
        Ok(Self {
            body,
            pen: quill()?.prepare(),
        })
    }

    pub(super) fn spawn(
        self,
        world: &mut World,
        here: &mut Here,
        seat: Place,
    ) -> EngineResult<EntityId> {
        let keeper = world.spawn_animated(self.body, seat)?;
        here.spawned.panes.push(keeper);
        world.play_animation(keeper, "Sit")?;
        let pen = world.place_prepared(self.pen, seat)?;
        here.spawned.panes.push(pen);
        world.attach_to_bone(pen, keeper, GRIP, Place::default())?;
        Ok(keeper)
    }
}

fn quill() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let shaft = |t: f32| v(0.083 * t * t, 0.06 + t * 0.41, 0.011);
    beam(&mut m, shaft(0.), shaft(0.26), 0.015, brass())?;
    for i in 0..14 {
        let t = i as f32 / 14.;
        let u = t + 1. / 14.;
        beam(&mut m, shaft(t), shaft(u), 0.009, brass())?;
        let edge = |t: f32, s: f32| {
            let w = (PI * t).sin().max(0.).sqrt();
            shaft(t) + v(s * w * 0.054, w * 0.058, w * 0.011)
        };
        for s in [-1., 1.] {
            let points = [shaft(t), edge(t + 0.006, s), edge(u - 0.006, s), shaft(u)];
            for normal in [-Vec3::Z, Vec3::Z] {
                quad(
                    &mut m,
                    &Mat4::IDENTITY,
                    points,
                    normal,
                    if s > 0. {
                        rgb(255, 244, 197)
                    } else {
                        rgb(157, 219, 207)
                    },
                )?;
            }
        }
    }
    Ok(m)
}
