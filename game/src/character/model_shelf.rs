//! Character, creature and garment files are read once and shared.
//!
//! Every wardrobe, crowd and creature asks for its files itself, so one
//! pair of eyebrows was read 25 times for one town, and each reading stayed
//! in RAM (2026-12-19). A model's lists and maps are shared by its copies
//! (Engine's `Shared` and `MapBytes`), so a copy from here costs next to
//! nothing until somebody changes it.

use engine::prelude::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

/// How long a file nobody uses stays, for the next one who asks.
const IDLE: Duration = Duration::from_secs(60);

/// Mutate only via [`load`].
#[derive(Default)]
struct Shelf(HashMap<(PathBuf, u32), (AnimatedModel, Instant)>);

fn shelf() -> MutexGuard<'static, Shelf> {
    static SHELF: OnceLock<Mutex<Shelf>> = OnceLock::new();
    SHELF
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Whether a copy of `model` is in use somewhere.
fn used(model: &AnimatedModel) -> bool {
    model.meshes.iter().any(|m| m.positions.is_shared())
}

impl Shelf {
    fn take(&mut self, path: &Path, map_max: u32, now: Instant) -> Option<AnimatedModel> {
        let (model, asked) = self.0.get_mut(&(path.to_path_buf(), map_max))?;
        *asked = now;
        Some(model.clone())
    }

    /// Lets go of what nobody uses, puts `model` up and hands out a copy:
    /// of the one that is there if two threads read the file together.
    fn put(
        &mut self,
        path: PathBuf,
        map_max: u32,
        model: AnimatedModel,
        now: Instant,
    ) -> AnimatedModel {
        self.0
            .retain(|_, (m, asked)| used(m) || now.duration_since(*asked) < IDLE);
        self.0
            .entry((path, map_max))
            .or_insert((model, now))
            .0
            .clone()
    }
}

/// The model in `path`, its maps limited to `map_max` texels a side on the
/// loading worker, before dressing, tinting or building crowd variants.
pub(super) fn load(path: &Path, root: &Path, map_max: u32) -> EngineResult<AnimatedModel> {
    if let Some(had) = shelf().take(path, map_max, Instant::now()) {
        return Ok(had);
    }
    // Not under the lock: other files are read at the same time.
    let mut model = AnimatedModel::load_with(path, root, &EngineLimits::default())?;
    for mesh in &mut model.meshes {
        mesh.limit_texture_size(map_max);
    }
    model.pack();
    Ok(shelf().put(path.to_path_buf(), map_max, model, Instant::now()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::anim::{Skeleton, SkinMesh};

    fn model() -> AnimatedModel {
        AnimatedModel {
            skeleton: Skeleton {
                joint_names: vec![],
                parents: vec![],
                inverse_bind: vec![],
                joint_node_indices: vec![],
                root_transforms: vec![],
            },
            meshes: vec![SkinMesh {
                positions: vec![Vec3::ZERO; 3].into(),
                normals: Default::default(),
                colors: Default::default(),
                uvs: Default::default(),
                joints: Default::default(),
                weights: Default::default(),
                indices: Default::default(),
                double_sided: false,
                albedo: None,
                maps: Default::default(),
                morphs: vec![],
                material: String::new(),
                push: Default::default(),
            }],
            clips: vec![],
            bind_local: vec![],
            morph_targets: vec![],
            colliders: vec![],
            cloth: None,
        }
    }

    #[test]
    fn a_file_is_shared_while_used_and_goes_when_idle() {
        let (mut shelf, start) = (Shelf::default(), Instant::now());
        let a = shelf.put("a".into(), 512, model(), start);
        // Two threads read it together: both get the first one's.
        let twin = shelf.put("a".into(), 512, model(), start);
        assert!(twin.meshes[0].positions.shares(&a.meshes[0].positions));
        let again = shelf.take(Path::new("a"), 512, start).expect("it is there");
        assert!(again.meshes[0].positions.shares(&a.meshes[0].positions));
        drop(shelf.put("b".into(), 512, model(), start));
        let late = start + IDLE * 2;
        drop(shelf.put("c".into(), 512, model(), late));
        assert!(
            shelf.take(Path::new("a"), 512, late).is_some(),
            "still worn"
        );
        assert!(shelf.take(Path::new("b"), 512, late).is_none(), "nobody's");
    }
}
