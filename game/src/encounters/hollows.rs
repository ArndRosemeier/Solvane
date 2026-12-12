//! Dungeon inhabitants are ordinary validated camps. The host owns waking,
//! named replacement, drops, group credit and respawn for all of them.
use super::{check_camp, folk, Camp, CampMob, CreatureLooks, EncounterError, EncountersFile};
use serde::Deserialize;
use solvane_areas::dungeon::{PieceKind, Warren};
use solvane_rules::Rules;

/// One social group per chamber. Mutate only via EncountersFile::dungeon_camps.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Recipe {
    sentries: Vec<Vec<String>>,
    packs: Vec<Vec<String>>,
    wards: Vec<Vec<String>>,
    guardian: String,
    named: Vec<String>,
}

impl EncountersFile {
    /// Resolve both authored dungeons and generated hollows at load time.
    /// The generated guardian gets a stable save key independent of room count.
    pub fn dungeon_camps(
        &self,
        w: &Warren,
        rules: &Rules,
        looks: &CreatureLooks,
    ) -> Result<Vec<Camp>, EncounterError> {
        let Some(h) = w.hollow() else {
            return self.camps(w.id(), rules, looks);
        };
        let recipe = self.hollows.get(&h.theme).ok_or_else(|| {
            EncounterError(format!("{}: no encounter recipe for {}", w.id(), h.theme))
        })?;
        let rooms: Vec<_> = w
            .file()
            .pieces
            .iter()
            .filter_map(|piece| match &piece.kind {
                PieceKind::Chamber { at, .. } => Some((*at, &piece.id)),
                _ => None,
            })
            .collect();
        let mut camps = Vec::with_capacity(rooms.len());
        // Breadth-first order from the generator puts the guardian in a
        // furthest room. Face the actual approach, including on branches.
        for (i, &([x, y, z], room)) in rooms.iter().enumerate() {
            let from = w
                .file()
                .pieces
                .iter()
                .find_map(|piece| {
                    let PieceKind::Tunnel { points, .. } = &piece.kind else {
                        return None;
                    };
                    let (p, q) = (*points.first()?, *points.last()?);
                    let toward = if p == [x, y, z] {
                        q
                    } else if q == [x, y, z] {
                        p
                    } else {
                        return None;
                    };
                    if i != 0 && !rooms[..i].iter().any(|(at, _)| *at == toward) {
                        return None;
                    }
                    Some(toward)
                })
                .unwrap_or(w.file().site.yard.at);
            let yaw = (from[0] - x).atan2(from[2] - z);
            let finale = i + 1 == rooms.len();
            let id = format!("{}_{}", w.id(), if finale { "guardian" } else { room });
            let pack = recipe.pack(i, rooms.len(), w.file().seed, h.level, rules)?;
            let mut mobs = Vec::new();
            for (creature, level) in pack {
                mobs.push(CampMob {
                    creature: creature.into(),
                    level,
                    at: [0., 0.],
                    yaw_deg: yaw.to_degrees(),
                    role: folk(),
                    perch_y: None,
                });
            }
            if !finale && mobs.len() == 2 {
                let (sin, cos) = yaw.sin_cos();
                for (m, dx) in mobs.iter_mut().zip([-1.15, 1.15]) {
                    m.at = [dx * cos, -dx * sin];
                }
            }
            let camp = Camp {
                id,
                name: w.file().name.clone(),
                at: [x, z],
                y: Some(y),
                site: None,
                patrol: None,
                mobs,
                sleeps: true,
                active: vec![],
                named: if finale { vec![[1, 0]] } else { vec![] },
                watch: None,
                starter: false,
                window: None,
                perches: vec![],
            };
            check_camp(&camp, rules, looks)?;
            camps.push(camp);
        }
        Ok(camps)
    }
}

impl Recipe {
    fn pack<'a>(
        &'a self,
        i: usize,
        count: usize,
        seed: u64,
        level: u32,
        rules: &Rules,
    ) -> Result<Vec<(&'a str, u32)>, EncounterError> {
        if i + 1 == count {
            let mut rare = None;
            for id in &self.named {
                let boss = rules.boss(id).map_err(|e| EncounterError(e.to_string()))?;
                let distance = boss.level.abs_diff(level + 1);
                if boss.level.abs_diff(level) <= 1 && rare.is_none_or(|(d, _, _)| distance < d) {
                    rare = Some((distance, id.as_str(), boss.level));
                }
            }
            let Some((_, id, l)) = rare else {
                return Err(EncounterError(format!(
                    "no named guardian near level {level} for {}",
                    self.guardian
                )));
            };
            return Ok(vec![(&self.guardian, level), (id, l)]);
        }
        let choices = if i == 0 {
            &self.sentries
        } else if i + 2 == count {
            &self.wards
        } else {
            &self.packs
        };
        if choices.is_empty() {
            return Err(EncounterError(format!(
                "{}: empty pack table",
                self.guardian
            )));
        }
        let salt = if i + 2 == count { 0 } else { i as u64 + 1 };
        let index = (engine::rng::mix64(seed ^ salt) % choices.len() as u64) as usize;
        let pack = &choices[index];
        if !(1..=2).contains(&pack.len()) {
            return Err(EncounterError(format!(
                "{}: one or two defenders per group",
                self.guardian
            )));
        }
        Ok(pack.iter().map(|id| (id.as_str(), level)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_rules::loot::DropShare;
    use std::collections::BTreeSet;

    #[test]
    fn hollow_rosters_cover_every_tier_and_named_rewards_are_personal() {
        let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
        let rules = Rules::load(&data).unwrap();
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let book = EncountersFile::load(&data.join("encounters.json")).unwrap();
        let mut elements = BTreeSet::new();
        for r in book.hollows.values() {
            for group in r.sentries.iter().chain(&r.packs).chain(&r.wards) {
                assert!((1..=2).contains(&group.len()));
                for id in group {
                    let creature = rules.creature(id).unwrap();
                    assert!(creature.levels[0] <= 3 && creature.levels[1] >= 7);
                    for model in looks.models_of(id).unwrap() {
                        if model.ends_with("_elemental") {
                            elements.insert(model);
                        }
                    }
                }
            }
            for level in 3..=7 {
                let fin = r.pack(2, 3, 0, level, &rules).unwrap();
                for &(id, l) in &fin {
                    looks.models_of(id).unwrap();
                    assert!(rules.drop_context(id, l, true).unwrap().dungeon);
                }
                let (id, l) = fin[1];
                let mut ctx = rules.drop_context(id, l, true).unwrap();
                ctx.first_kill = true;
                ctx.share = DropShare::SeededOnly;
                let loot = rules.roll_drop(&ctx, 79).unwrap();
                assert_eq!(loot.items.len(), 1, "{id}");
                assert!(loot.items[0].aspect.is_some());
            }
        }
        assert_eq!(elements.len(), 4);
    }
}
