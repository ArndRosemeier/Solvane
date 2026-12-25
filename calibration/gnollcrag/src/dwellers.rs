//! `GNOLL_MOBS=<camp>,<camp>...`: the creatures of these camps (ids of
//! `data/encounters.json`, or the start of ids: `hall_`) stand in their rooms, so
//! that a boss can be judged against its hall without the whole game.
//! `GNOLL_ACT=cast` or `aloft` shows them casting or in the air.
use super::{bad, root, setting};
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
use solvane_game::bodies::{moves::Doing, CreatureModels};
use solvane_game::encounters::{CreatureLooks, EncountersFile};
use std::path::Path;

/// One creature: its model and where it stands.
struct Dweller {
    model: String,
    at: Vec3,
    yaw_deg: f32,
}

pub struct Dwellers {
    models: CreatureModels,
    all: Vec<Dweller>,
    doing: Doing,
}

impl Dwellers {
    /// Those `GNOLL_MOBS` names, or none.
    pub fn load(data: &Path, warren: &Warren) -> EngineResult<Option<Self>> {
        let Some(wanted) = setting("GNOLL_MOBS") else {
            return Ok(None);
        };
        let wanted: Vec<&str> = wanted.split(',').map(str::trim).collect();
        let file = EncountersFile::load(&data.join("encounters.json")).map_err(bad)?;
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).map_err(bad)?;
        let (mut ids, mut all) = (vec![], vec![]);
        for camp in file.maps.values().flat_map(|m| &m.camps) {
            let Some(y) = camp
                .y
                .filter(|_| wanted.iter().any(|w| camp.id.starts_with(w)))
            else {
                continue;
            };
            // A camp's height is a rough one: the floor within two metres of it.
            let floor = |x, z| {
                [0.0, -1.0, 1.0, -2.0, 2.0]
                    .iter()
                    .find_map(|d| warren.drawn_floor(x, y + d, z))
                    .unwrap_or(y)
            };
            for mob in &camp.mobs {
                let [dx, dz] = mob.at;
                let (x, z) = (camp.at[0] + dx, camp.at[1] + dz);
                all.push(Dweller {
                    model: looks.models_of(&mob.creature).map_err(bad)?[0].clone(),
                    at: Vec3::new(x, floor(x, z), z),
                    yaw_deg: mob.yaw_deg,
                });
                ids.push(mob.creature.clone());
            }
        }
        if all.is_empty() {
            return Err(bad(format!(
                "GNOLL_MOBS: no camp of {wanted:?} under the ground"
            )));
        }
        let game = root().join("../../game");
        let models = CreatureModels::load(
            &game.join("assets/creatures"),
            &game.join("../assets"),
            looks,
            &ids,
        )?;
        let act = setting("GNOLL_ACT").unwrap_or_default();
        let doing = Doing {
            casting: act == "cast",
            aloft: act == "aloft",
            ..Doing::default()
        };
        Ok(Some(Self { models, all, doing }))
    }

    pub fn spawn(&self, world: &mut World) -> EngineResult<()> {
        for d in &self.all {
            let m = &self.models.models[&d.model];
            let place = Place::new(d.at.x, d.at.y, d.at.z)
                .with_yaw_deg(d.yaw_deg)
                .with_scale(m.scale);
            let body = world.spawn_animated_shared(m.model.clone(), place)?;
            world.set_anim_graph(body, self.models.graph(&d.model))?;
            world.report(format!("dweller_{}", d.model), format!("{:.2?}", d.at));
            self.models.show_doing(world, body, &d.model, self.doing)?;
        }
        world.report("dwellers", self.all.len());
        Ok(())
    }
}
