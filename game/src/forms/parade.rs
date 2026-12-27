//! An animated procession follows the positions actually visited by its owner.
//! No world units, pet slots, collision bodies or network timers of its own.
use super::{feet_and_yaw, Bodies, CreatureModels};
use engine::prelude::*;
use solvane_base::flat;
use solvane_rules::{data::Pastime, fight::Fight, UnitId};
use std::collections::{BTreeMap, VecDeque};

pub(super) fn cast(show: &Pastime) -> Option<(&str, f32, u8, bool)> {
    match show {
        Pastime::Costume { .. } => None,
        Pastime::Train { creature, scale, count } => Some((creature, *scale, *count, false)),
        Pastime::Orbit { creature, scale, count } => Some((creature, *scale, *count, true)),
    }
}

fn company<'a>(fight: &'a Fight<'_>, unit: UnitId) -> Option<&'a Pastime> {
    let u = fight.units().get(unit).filter(|u| u.alive())?;
    u.statuses(fight.time()).find_map(|(s, ..)| s.pastime.as_deref())
}

/// Mutate only via Trail::visit. Newest samples come first.
#[derive(Default)]
struct Trail(VecDeque<Vec3>);

impl Trail {
    fn visit(&mut self, feet: Vec3) {
        if let Some(last) = self.0.front() {
            let d = feet.distance(*last);
            if d < 0.08 {
                return;
            }
            if d > 5.0 {
                self.0.clear();
            }
        }
        self.0.push_front(feet);
        self.0.truncate(80);
    }

    fn behind(&self, mut at: Vec3, mut yaw: f32, mut gap: f32) -> (Vec3, f32) {
        for &earlier in &self.0 {
            let d = at.distance(earlier);
            if d < 0.001 {
                continue;
            }
            if flat::dist(at, earlier) > 0.001 {
                yaw = flat::yaw_to(earlier, at);
            }
            if d >= gap {
                return (at.lerp(earlier, gap / d), yaw);
            }
            at = earlier;
            gap -= d;
        }
        (flat::ahead(at.to_array(), yaw, -gap).into(), yaw)
    }
}

/// Mutate only via Parades::update and clear.
#[derive(Default)]
pub(super) struct Parades(BTreeMap<UnitId, Line>);

struct Line {
    show: Pastime,
    trail: Trail,
    figures: Vec<(EntityId, Vec3)>,
    last: f32,
}

impl Parades {
    pub(super) fn clear(&mut self, world: &mut World) {
        for (_, line) in std::mem::take(&mut self.0) {
            line.remove(world);
        }
    }

    pub(super) fn update(
        &mut self, world: &mut World, bodies: &Bodies, fight: &Fight, models: &CreatureModels, now: f32,
    ) -> EngineResult<()> {
        self.0.retain(|&unit, line| {
            let keep = bodies.get(unit).is_some() && company(fight, unit) == Some(&line.show);
            if !keep {
                line.remove(world);
            }
            keep
        });
        for (&unit, owner) in &bodies.units {
            let Some(show) = company(fight, unit) else { continue };
            let Some((creature, size, count, orbit)) = cast(show) else { continue };
            let Some((feet, yaw)) = feet_and_yaw(world, owner.entity) else { continue };
            let line = self.0.entry(unit).or_insert_with(|| Line {
                show: show.clone(), trail: Trail::default(), figures: vec![], last: now,
            });
            let id = models.looks.models_of(creature)
                .map_err(|e| EngineError::InvalidValue(e.to_string()))?.first()
                .ok_or_else(|| EngineError::InvalidValue(format!("no figure for {creature}")))?;
            let cm = models.models.get(id).ok_or_else(||
                EngineError::InvalidValue(format!("missing figure {id}")))?;
            let scale = size * cm.scale;
            line.trail.visit(feet);
            for i in 0..count {
                let (at, turn) = if orbit {
                    let phase = i as f32 * 360. / count as f32 + now * 68.;
                    let mut at = Vec3::from_array(flat::ahead(feet.to_array(), phase, 0.82));
                    at.y += owner.height_m * 0.72 + (phase * 2.).to_radians().sin() * 0.16;
                    (at, phase + 90.)
                } else {
                    line.trail.behind(feet, yaw, (i + 1) as f32 * (0.54 + 0.56 * size))
                };
                let place = Place::new(at.x, at.y, at.z).with_yaw_deg(turn).with_scale(scale);
                if line.figures.len() <= i as usize {
                    let entity = world.spawn_animated_shared(cm.model.clone(), place)?;
                    line.figures.push((entity, at));
                    world.set_anim_graph(entity, models.graph(id))?;
                }
                let (entity, prev) = &mut line.figures[i as usize];
                let speed = at.distance(*prev) / (now - line.last).max(0.001);
                world.set_place(*entity, place)?;
                world.set_anim_value(*entity, "speed", (speed / scale).min(cm.run_mps))?;
                *prev = at;
            }
            line.last = now;
        }
        Ok(())
    }
}

impl Line {
    fn remove(&self, world: &mut World) {
        for &(entity, _) in &self.figures {
            world.despawn(entity);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn followers_round_the_corner_and_leave_the_old_trail_at_a_gate() {
        let mut path = Trail::default();
        for p in [Vec3::ZERO, Vec3::Z, Vec3::new(1., 0., 1.)] {
            path.visit(p);
        }
        let (p, _) = path.behind(Vec3::new(1., 0., 1.), 90., 1.5);
        assert!(p.distance(Vec3::Z * 0.5) < 0.001);
        path.visit(Vec3::splat(500.));
        assert_eq!(path.0.len(), 1);
    }
}
