//! Gravestones in the world (`death.json`, host_death.rs): a weathered
//! headstone where each player at the table fell and has not yet recovered,
//! with a name over it. One's own carries a pale chevron that shows at any
//! distance, so it can be found again.

use crate::host::Host;
use crate::intent::PlayerId;
use engine::parallel::Job;
use engine::prelude::*;
use solvane_base::flat::Turn;
use std::collections::BTreeMap;

/// The echo's pale blue (the chevron and the name of one's own stone).
const ECHO: (u8, u8, u8) = (150, 200, 255);

#[derive(Default)]
pub struct Gravestones {
    /// Player, the stone's place, and its entity.
    shown: BTreeMap<PlayerId, ([f32; 3], EntityId)>,
    carved: Carved,
}

/// The headstones of the old family plot at Thornwall: worn, chipped and
/// grown over. Read on a thread of their own when the first stone is wanted.
const KINDS: [&str; 2] = ["headstone_round", "headstone_shoulder"];
/// How far a stone sinks into the ground under its lower end, m.
const SUNK_M: f32 = 0.08;

/// How much of its colour the weather has left, red, green and blue.
const WEATHERED: [f32; 3] = [0.7, 0.69, 0.64];

fn headstones() -> EngineResult<Vec<PreparedMesh>> {
    let root = crate::game_root().join("assets/props");
    (KINDS.iter())
        .map(|kind| {
            let file = root.join(format!("thornwall/prop_thornwall_{kind}.glb"));
            let mut stone = crate::material_assets::mesh(file, &root)?;
            // Out in the open it is greyer and further grown over than the
            // ones of the plot.
            if let Some(mut face) = stone.albedo().cloned() {
                for texel in face.rgba.chunks_exact_mut(4) {
                    for (c, share) in texel.iter_mut().zip(WEATHERED) {
                        *c = (f32::from(*c) * share) as u8;
                    }
                }
                stone.set_albedo_map(face)?;
            }
            stone.set_growth(Growth { moss: 0.35, lichen: 0.6, stains: 0.8 })?;
            Ok(stone.prepare())
        })
        .collect()
}

/// The stones to set up, once they are read.
#[derive(Default)]
enum Carved {
    #[default]
    Unasked,
    Coming(Job<EngineResult<Vec<PreparedMesh>>>),
    Here(Vec<PreparedMesh>),
}

impl Carved {
    /// The stones, or `None` while they are still being read.
    fn get(&mut self) -> EngineResult<Option<&[PreparedMesh]>> {
        match self {
            Carved::Unasked => {
                *self = Carved::Coming(Job::start("gravestones", headstones)?);
            }
            Carved::Coming(job) => {
                if let Some(read) = job.poll() {
                    *self = Carved::Here(read.map_err(EngineError::InvalidValue)??);
                }
            }
            Carved::Here(_) => {}
        }
        Ok(match self {
            Carved::Here(stones) => Some(stones),
            _ => None,
        })
    }
}

/// Where a stone stands that marks the spot `at`: turned and leaning a
/// little, its foot in the ground at both ends however the ground slopes.
fn stood(world: &World, at: [f32; 3]) -> Place {
    let turn = (at[0] * 7.3 + at[2] * 3.1).sin();
    let along = Turn::deg(turn * 25.0).to_world([0.28, 0.0]);
    let floor = [-1.0, 0.0, 1.0]
        .map(|end| {
            let over = Vec3::new(at[0] + along[0] * end, at[1] + 1.5, at[2] + along[1] * end);
            let hit = world.cast_ray(over, -Vec3::Y, 3.0);
            hit.map_or(at[1], |hit| hit.point.y)
        })
        .into_iter()
        .fold(f32::INFINITY, f32::min);
    Place::new(at[0], floor - SUNK_M, at[2])
        .with_yaw_deg(turn * 25.0)
        .with_roll_deg(3.0 + turn * 2.0)
        .with_pitch_deg(turn * 4.0)
        .with_scale(1.1)
}

/// One stone of each kind side by side, 1.4 m apart, for a scene.
pub fn row(world: &mut World) -> EngineResult<()> {
    for (i, stone) in headstones()?.into_iter().enumerate() {
        world.place_prepared(stone, stood(world, [i as f32 * 1.4 - 0.7, 0.0, 0.0]))?;
    }
    Ok(())
}

impl Gravestones {
    /// Until release the fallen player occupies this exact spot. Guests
    /// receive the host's current stones but not its save name.
    pub fn location(host: &Host, who: PlayerId) -> Option<[f32; 3]> {
        let p = host.player(who)?;
        let s = p.kit.gravestone.as_ref()?;
        (p.dead_since.is_none() && (host.is_mirror() || s.world == host.world_name()))
            .then_some(s.feet)
    }

    /// Shows the stones as they stand in `host` now (call every frame; it
    /// only spawns or moves what changed).
    pub fn sync(&mut self, world: &mut World, host: &Host, me: PlayerId) -> EngineResult<()> {
        let mut want: BTreeMap<PlayerId, ([f32; 3], String)> = BTreeMap::new();
        for (who, p) in host.players() {
            if let Some(at) = Self::location(host, who) {
                let name = if who == me {
                    "Your gravestone".to_string()
                } else {
                    format!("{}'s gravestone", p.name)
                };
                want.insert(who, (at, name));
            }
        }
        let gone: Vec<PlayerId> = self
            .shown
            .iter()
            .filter(|(w, (at, _))| want.get(*w).is_none_or(|(to, _)| to != at))
            .map(|(w, _)| *w)
            .collect();
        for w in gone {
            if let Some((_, id)) = self.shown.remove(&w) {
                world.despawn(id);
            }
        }
        for (who, (at, name)) in want {
            if self.shown.contains_key(&who) {
                continue;
            }
            let Some(stones) = self.carved.get()? else {
                break; // still being read: they stand a moment later
            };
            let stone = stones[(at[0] + at[2]).abs() as usize % stones.len()].clone();
            // A stone set down on a slope (Summon Remains puts it a step in
            // front of the caster) stands on the ground there, not at the
            // height of the feet it was carried from.
            let id = world.place_prepared(stone, stood(world, at))?;
            let (r, g, b) = ECHO;
            let mut label = Label::new(name).size(15.0).above(1.5).max_distance(60.0);
            if who == me {
                label = label.color(rgb(r, g, b)).mark(Some(rgb(r, g, b)));
            }
            world.set_label(id, label)?;
            self.shown.insert(who, (at, id));
        }
        Ok(())
    }
}
