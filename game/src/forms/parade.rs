//! Only magic in orbit needs decorative figures. Train members have their own pet bodies.
use super::{feet_and_yaw, Art, Bodies, Figure};
use engine::prelude::*;
use solvane_base::flat;
use solvane_rules::{data::Pastime, fight::Fight, UnitId};
use std::collections::BTreeMap;

fn orbit(show: &Pastime) -> Option<(&str, f32, u8)> {
    match show {
        Pastime::Costume { .. } | Pastime::Train { .. } => None,
        Pastime::Orbit { creature, scale, count } => Some((creature, *scale, *count)),
    }
}

fn company<'a>(fight: &'a Fight<'_>, unit: UnitId) -> Option<&'a Pastime> {
    let u = fight.units().get(unit).filter(|u| u.alive())?;
    u.statuses(fight.time())
        .find_map(|(s, ..)| s.pastime.as_deref())
}

/// Mutate only via Parades::update and clear.
#[derive(Default)]
pub(super) struct Parades(BTreeMap<UnitId, Line>);

struct Line {
    show: Pastime,
    figures: Vec<Figure>,
}

impl Parades {
    pub(super) fn clear(&mut self, world: &mut World) {
        for (_, mut line) in std::mem::take(&mut self.0) {
            line.remove(world);
        }
    }

    pub(super) fn update(
        &mut self,
        world: &mut World,
        bodies: &Bodies,
        fight: &Fight,
        art: Art,
    ) -> EngineResult<()> {
        self.0.retain(|&unit, line| {
            let keep = bodies.get(unit).is_some() && company(fight, unit) == Some(&line.show);
            if !keep {
                line.remove(world);
            }
            keep
        });
        for (&unit, owner) in &bodies.units {
            let Some(show) = company(fight, unit) else {
                continue;
            };
            let Some((creature, size, count)) = orbit(show) else {
                continue;
            };
            let Some((feet, _)) = feet_and_yaw(world, owner.entity) else {
                continue;
            };
            let line = self.0.entry(unit).or_insert_with(|| Line {
                show: show.clone(),
                figures: vec![],
            });
            for i in 0..count {
                let phase = i as f32 * 360. / count as f32 + art.now * 68.;
                let mut at = Vec3::from_array(flat::ahead(feet.to_array(), phase, 0.82));
                at.y += owner.height_m * 0.72 + (phase * 2.).to_radians().sin() * 0.16;
                let turn = phase + 90.;
                if line.figures.len() <= i as usize {
                    line.figures
                        .push(Figure::new(world, art.models, creature, at, true)?);
                }
                let seed = (unit as u32).wrapping_mul(31).wrapping_add(i as u32);
                line.figures[i as usize].show(world, art, at, turn, size, seed)?;
            }
        }
        Ok(())
    }
}

impl Line {
    fn remove(&mut self, world: &mut World) {
        for figure in &mut self.figures {
            figure.remove(world);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_orbits_get_decorative_bodies() {
        let rules = solvane_rules::test_rules();
        let preloaded = crate::forms::creatures(rules);
        let mut train = false;
        for show in rules.classes.keys().flat_map(|class| rules.class_spells(class))
            .flat_map(|a| a.effects.statuses.iter())
            .filter_map(|s| s.pastime.as_deref())
        {
            assert_eq!(orbit(show).is_some(), matches!(show, Pastime::Orbit { .. }));
            if let Pastime::Train { creature, .. } = show {
                train = true;
                assert!(preloaded.contains(creature));
            }
        }
        assert!(train);
    }
}
