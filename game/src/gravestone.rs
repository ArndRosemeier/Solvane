//! Gravestones in the world (`death.json`, host_death.rs): a weathered
//! headstone where each player at the table fell and has not yet recovered,
//! with a name over it. One's own carries a pale chevron that shows at any
//! distance, so it can be found again.

use crate::host::Host;
use crate::intent::PlayerId;
use engine::prelude::*;
use std::collections::BTreeMap;

/// The echo's pale blue (the chevron and the name of one's own stone).
const ECHO: (u8, u8, u8) = (150, 200, 255);

#[derive(Default)]
pub struct Gravestones {
    /// Player, the stone's place, and its entity.
    shown: BTreeMap<PlayerId, ([f32; 3], EntityId)>,
    mesh: Option<Mesh>,
}

/// A small, worn headstone made around its foot: a slab with a rounded
/// head on a rough plinth, leaning a little.
fn headstone() -> EngineResult<Mesh> {
    let stone = rgb(118, 116, 110);
    let dark = rgb(84, 82, 78);
    let mut m = Shape::box_at((0.0, 0.07, 0.0), (0.78, 0.14, 0.36), dark)?;
    m.append_translated(
        &Shape::box_at((0.0, 0.0, 0.0), (0.56, 0.72, 0.15), stone)?,
        Vec3::new(0.0, 0.5, 0.0),
    )?;
    m.append_translated(
        &Shape::cylinder((0.0, 0.0, 0.0), (0.0, 0.0, 1.0), 0.28, 0.15, 14, stone)?,
        Vec3::new(0.0, 0.86, 0.0),
    )?;
    // A chipped corner and a stub of a broken kerb in front.
    m.append_translated(
        &Shape::box_at((0.0, 0.0, 0.0), (0.12, 0.1, 0.1), dark)?,
        Vec3::new(0.3, 0.19, 0.12),
    )?;
    m.append_translated(
        &Shape::box_at((0.0, 0.0, 0.0), (0.5, 0.08, 0.1), dark)?,
        Vec3::new(-0.05, 0.04, 0.55),
    )?;
    Ok(m)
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
            if self.mesh.is_none() {
                self.mesh = Some(headstone()?);
            }
            // A stone set down on a slope (Summon Remains puts it a step in
            // front of the caster) stands on the ground there, not at the
            // height of the feet it was carried from.
            let floor = world
                .cast_ray(Vec3::new(at[0], at[1] + 1.5, at[2]), -Vec3::Y, 3.0)
                .map_or(at[1], |hit| hit.point.y);
            let id = world.spawn(self.mesh.clone().expect("made above"));
            let yaw = (at[0] * 7.3 + at[2] * 3.1).sin() * 25.0;
            world.set_place(
                id,
                Place::new(at[0], floor - 0.04, at[2])
                    .with_yaw_deg(yaw)
                    .with_roll_deg(4.0),
            )?;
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
