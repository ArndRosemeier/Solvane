//! Each visible speaker contributes at most one sign. All speakers share
//! the same prepared meshes and one batch per moving part.
mod art;
mod dance;
#[cfg(test)]
mod tests;

use super::*;
use dance::Beat;
use crate::bodies::Con;
use solvane_rules::quests::QuestMark;
use Sign::*;

/// The shape and colour of a sign: work wears the colour that a creature of
/// the quest's level has for this player.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sign {
    Offer(Con),
    Talk,
    Return,
    Locked,
}

impl Sign {
    fn of(mark: QuestMark, rules: &Rules, level: u32) -> Self {
        match mark {
            QuestMark::Offer(quest) => Offer(Con::between(rules, level, quest)),
            QuestMark::Talk => Talk,
            QuestMark::Return => Return,
            QuestMark::Locked => Locked,
        }
    }

    /// Work far below the player and work that is locked keep still.
    fn playful(self) -> bool {
        !matches!(self, Locked | Offer(Con::Grey))
    }
}

fn hook(mark: Sign) -> bool {
    matches!(mark, Talk | Return)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Part {
    Stem(Sign),
    Gem(Sign),
    Spark,
}

const PARTS: [Part; 23] = [
    Part::Stem(Offer(Con::Grey)),
    Part::Gem(Offer(Con::Grey)),
    Part::Stem(Offer(Con::Green)),
    Part::Gem(Offer(Con::Green)),
    Part::Stem(Offer(Con::LightBlue)),
    Part::Gem(Offer(Con::LightBlue)),
    Part::Stem(Offer(Con::DarkBlue)),
    Part::Gem(Offer(Con::DarkBlue)),
    Part::Stem(Offer(Con::White)),
    Part::Gem(Offer(Con::White)),
    Part::Stem(Offer(Con::Yellow)),
    Part::Gem(Offer(Con::Yellow)),
    Part::Stem(Offer(Con::Orange)),
    Part::Gem(Offer(Con::Orange)),
    Part::Stem(Offer(Con::Red)),
    Part::Gem(Offer(Con::Red)),
    Part::Stem(Return),
    Part::Gem(Return),
    Part::Stem(Talk),
    Part::Gem(Talk),
    Part::Stem(Locked),
    Part::Gem(Locked),
    Part::Spark,
];

use engine::parallel::Job;
use solvane_base::{
    flat,
    rng::{name_hash, unit_of_u64},
};
use std::collections::{BTreeMap, VecDeque};

#[derive(Default)]
pub(super) struct Signs {
    loading: Option<Job<EngineResult<VecDeque<PreparedMesh>>>>,
    ready: VecDeque<PreparedMesh>,
    batches: Vec<Batch>,
    actors: BTreeMap<String, Actor>,
    accepted: Option<String>,
}

struct Batch {
    id: LodId,
    visible: bool,
    places: Vec<Place>,
}

#[derive(Default)]
struct Actor {
    near: bool,
    greeting: Option<f32>,
    departing: Option<f32>,
    visible: bool,
    recheck: f32,
    /// The last work seen here: its colour takes the bow when it is accepted.
    offered: Option<Con>,
}

impl Actor {
    fn beat(
        &mut self,
        mark: Option<Sign>,
        phase: f32,
        time: f32,
        distance: f32,
        accepted: bool,
    ) -> Option<Beat> {
        if distance > 7. {
            self.near = false;
            self.departing = None;
        } else if distance < 5.5 && !self.near {
            self.near = true;
            self.greeting = Some(time);
        }
        if accepted && distance <= 7. {
            self.departing = Some(time);
        }
        let farewell = self.departing.map_or(2., |t| (time - t) / 1.61);
        let mark = if farewell < 1. {
            Offer(self.offered.unwrap_or(Con::White))
        } else {
            if let Some(Offer(con)) = mark {
                self.offered = Some(con);
            }
            mark?
        };
        Some(Beat {
            mark,
            phase,
            time,
            farewell,
            approach: self.greeting.map_or(2., |t| time - t),
        })
    }
}

impl Signs {
    pub(super) fn accepted(&mut self, giver: &str) {
        self.accepted = Some(giver.to_owned());
    }

    fn prepare(&mut self, world: &mut World) -> EngineResult<bool> {
        if self.batches.len() == PARTS.len() {
            return Ok(true);
        }
        if self.loading.is_none() && self.ready.is_empty() {
            self.loading = Some(
                Job::start("quest signs", || {
                    PARTS
                        .into_iter()
                        .map(art::make)
                        .collect::<EngineResult<VecDeque<_>>>()
                })
                .map_err(|e| EngineError::InvalidValue(e.to_string()))?,
            );
        }
        if let Some(result) = self.loading.as_ref().and_then(Job::poll) {
            self.loading = None;
            self.ready = result.map_err(EngineError::InvalidValue)??;
        }
        for mesh in self.ready.drain(..self.ready.len().min(3)) {
            let id = world.spawn_lod_prepared(vec![(mesh, 70.)])?;
            for entity in world.lod_levels(id)? {
                world.set_casts_shadow(entity, false)?;
            }
            world.set_lod_places(id, &[])?;
            self.batches.push(Batch {
                id,
                visible: false,
                places: vec![],
            });
        }
        Ok(self.batches.len() == PARTS.len())
    }

    fn flush(&mut self, world: &mut World) -> EngineResult<()> {
        for batch in &mut self.batches {
            if batch.visible || !batch.places.is_empty() {
                world.set_lod_places(batch.id, &batch.places)?;
                batch.visible = !batch.places.is_empty();
                batch.places.clear();
            }
        }
        Ok(())
    }
}

impl QuestUi {
    /// Use the same live access and clock as the map, even in a guest's view.
    pub fn world_signs(
        &mut self,
        world: &mut World,
        host: &Host,
        who: PlayerId,
        givers: &[crate::townsfolk::Giver],
        me: EntityId,
        now: f32,
        options: &crate::options::Interface,
        hidden: bool,
    ) -> EngineResult<()> {
        let reading = self.open();
        let signs = &mut self.signs;
        let enabled = self.rules.quests.journal.floating_markers && options.quest_signs && !hidden;
        let player = host.player(who).filter(|_| enabled);
        let (Some(book), Some(player)) = (host.quests(), player) else {
            signs.accepted = None;
            signs.actors.clear();
            return signs.flush(world);
        };
        if !signs.prepare(world)? {
            return Ok(());
        }
        let accepted = if reading { None } else { signs.accepted.take() };
        let eye = world.camera().eye();
        let access = player.kit.quest_access(host.trade_day());
        let feet = Vec3::from_array(player.feet);
        for g in givers {
            let distance = eye.distance(g.feet);
            let Some(entity) = g.entity.filter(|_| distance <= 60.) else {
                signs.actors.remove(&g.id);
                continue;
            };
            let mark = book.quest_mark(&player.kit.quests, access, &g.id, options.locked_quests);
            let mark = mark.map(|m| Sign::of(m, &self.rules, access.level));
            let departing = accepted.as_deref() == Some(&g.id);
            if mark.is_none() && !departing && !signs.actors.contains_key(&g.id) {
                continue;
            }
            let phase = unit_of_u64(name_hash(71, &g.id));
            let actor = signs.actors.entry(g.id.clone()).or_default();
            let Some(beat) = actor.beat(mark, phase, now, feet.distance(g.feet), departing) else {
                signs.actors.remove(&g.id);
                continue;
            };
            if world
                .room_of(entity)
                .is_some_and(|room| !world.room_visible(room))
            {
                continue;
            }
            let head = world
                .bone_transform(entity, "head")
                .map(|m| m.w_axis.truncate())
                .unwrap_or(g.feet + Vec3::Y * 1.65);
            // Depth testing hides the sign itself. Also hide it above a low
            // roof or wall when the person underneath is out of sight.
            if now >= actor.recheck {
                actor.recheck = now + 0.1 + 0.05 * phase;
                actor.visible = world
                    .cast_ray_ignoring(eye, head - eye, head.distance(eye) - 0.25, me)
                    .is_none_or(|hit| hit.entity == Some(entity));
            }
            if !actor.visible {
                continue;
            }
            let mut center = g.feet;
            center.y = head.y.max(g.feet.y + 1.66) + 1.02 + distance * 0.023;
            let anchor = Place {
                position: center,
                scale: (0.50 + distance * 0.017).min(1.3),
                yaw_degrees: flat::yaw_to(center, eye),
                pitch_degrees: -(eye.y - center.y)
                    .atan2(flat::dist(eye, center))
                    .to_degrees(),
                ..Place::default()
            };
            beat.draw(anchor, |part, place| {
                let i = PARTS.iter().position(|p| *p == part).unwrap();
                signs.batches[i].places.push(place);
            });
        }
        signs.flush(world)
    }
}
