//! What a pack was found at (host_prey.rs, `found` in `ai.json`): the dead animal itself, as one
//! still picture of its own model. Made on a worker when the first of its kind comes into view.

use crate::ambient::MemoLand;
use crate::dungeon::landmarks::hewn::remains_of;
use crate::host::birds::Carrion;
use engine::parallel::Job;
use engine::prelude::*;
use solvane_rules::prey::Remains;
use std::collections::BTreeMap;

/// A carcass is drawn this near (m).
const SHOWN_M: f32 = 220.0;
/// Its ground is measured this far to each side (m).
const LIES_M: f32 = 0.6;

type Parts = Result<Vec<engine::mesh::PreparedMesh>, String>;

struct Lying {
    at: [f32; 3],
    parts: Vec<EntityId>,
}

/// The carcasses in the world. Mutate only via [`Self::update`].
#[derive(Default)]
pub struct Carcasses {
    making: Option<(usize, Remains, Job<Parts>)>,
    lying: BTreeMap<usize, Lying>,
}

impl Carcasses {
    pub fn update(&mut self, world: &mut World, land: &MemoLand, carrion: &[Carrion], focus: Vec3) -> EngineResult<()> {
        let near = |c: &&Carrion| c.remains.is_some() && Vec3::from_array(c.at).distance(focus) < SHOWN_M;
        let wanted: Vec<&Carrion> = carrion.iter().filter(near).collect();
        let gone: Vec<usize> = (self.lying.iter()).filter(|(_, l)| !wanted.iter().any(|c| c.at == l.at)).map(|(k, _)| *k).collect();
        for l in gone.iter().filter_map(|k| self.lying.remove(k)) {
            for part in l.parts {
                world.despawn(part);
            }
        }
        if let Some((_, _, job)) = &self.making {
            let Some(made) = job.poll() else { return Ok(()) };
            let (key, remains, _) = self.making.take().expect("it was there");
            let meshes = made.and_then(|m| m).map_err(EngineError::InvalidValue)?;
            // Nobody may want it any more.
            if let Some(c) = wanted.iter().find(|c| c.remains.as_ref() == Some(&remains) && !self.lies(c)) {
                let place = laid(land, c);
                let parts = meshes.into_iter().map(|m| world.spawn_prepared(m)).collect::<Vec<_>>();
                for part in &parts {
                    world.set_place(*part, place)?;
                }
                self.lying.insert(key, Lying { at: c.at, parts });
            }
            return Ok(());
        }
        if let Some(c) = wanted.iter().find(|c| !self.lies(c)) {
            let remains = c.remains.clone().expect("only those with remains");
            let of = remains.clone();
            let job = Job::start("carcass", move || {
                remains_of(&of).map(|parts| parts.into_iter().map(Mesh::prepare).collect()).map_err(|e| e.to_string())
            });
            let key = self.lying.last_key_value().map_or(0, |(k, _)| k + 1);
            self.making = Some((key, remains, job.map_err(|e| EngineError::InvalidValue(e.to_string()))?));
        }
        Ok(())
    }

    fn lies(&self, c: &Carrion) -> bool {
        self.lying.values().any(|l| l.at == c.at)
    }
}

/// Flat on the land, whichever way that slopes.
fn laid(land: &MemoLand, c: &Carrion) -> Place {
    let [x, _, z] = c.at;
    let h = |dx: f32, dz: f32| land.perch(x + dx, z + dz);
    let up = Vec3::new(h(-LIES_M, 0.0) - h(LIES_M, 0.0), 2.0 * LIES_M, h(0.0, -LIES_M) - h(0.0, LIES_M)).normalize();
    let turn = engine::glam::Quat::from_rotation_arc(Vec3::Y, up) * engine::glam::Quat::from_rotation_y(c.yaw_deg.to_radians());
    Place::new(x, h(0.0, 0.0), z).with_rotation(turn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn all() -> impl Iterator<Item = Remains> {
        let found = &solvane_rules::test_rules().ai.prey.found;
        found.of.iter().map(|k| Remains { model: k.model.clone(), clip: k.clip.clone() }).chain([found.other.clone()])
    }

    /// What the test below reads of a model's file. The rest is passed over: read whole, a dozen models took 300 ms.
    #[derive(serde::Deserialize)]
    struct Clips {
        animations: Vec<Named>,
    }
    #[derive(serde::Deserialize)]
    struct Named {
        name: Option<String>,
    }

    /// The game stops where one lies that has no such clip.
    // Over budget: without it the game can stop where a kill lies.
    #[test]
    fn every_kill_has_its_model_and_its_clip() {
        let mut seen = std::collections::BTreeSet::new();
        // Two kinds of deer lie there as the same model.
        for of in all().filter(|of| seen.insert((of.model.clone(), of.clip.clone()))) {
            let mut file = std::fs::File::open(crate::dungeon::landmarks::hewn::file_of(&of).0).unwrap();
            let mut head = [0u8; 20];
            file.read_exact(&mut head).unwrap();
            let mut text = vec![0u8; u32::from_le_bytes(head[12..16].try_into().unwrap()) as usize];
            file.read_exact(&mut text).unwrap();
            let glb: Clips = serde_json::from_slice(&text).unwrap();
            let clips: Vec<_> = glb.animations.iter().filter_map(|a| a.name.as_deref()).collect();
            let there = if of.clip.starts_with("falls ") { clips.iter().any(|c| c.eq_ignore_ascii_case("idle")) } else { clips.contains(&of.clip.as_str()) };
            assert!(there, "{of:?} has only {clips:?}");
        }
    }

    /// Every animal a pack may be found at lies down on the ground.
    #[test]
    #[ignore = "slow: reads whole animal models"]
    fn every_kill_lies_on_its_side() {
        for remains in all() {
            let parts = remains_of(&remains).unwrap();
            let boxes = parts.iter().map(|p| p.bounds().unwrap());
            let (lo, hi) = boxes.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), (a, b)| (l.min(a), h.max(b)));
            let size = hi - lo;
            println!("{remains:?}: {lo} to {hi}");
            assert!(size.y < 0.62 * size.x.max(size.z) && lo.y > -0.06 && lo.y < 0.0 && (lo + hi).with_y(0.0).length() < 0.01, "{remains:?} {lo} {hi}");
        }
    }
}
