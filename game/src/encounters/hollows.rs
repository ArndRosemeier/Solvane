//! Dungeon inhabitants are ordinary validated camps. The host owns waking,
//! named replacement, drops, group credit and respawn for all of them.
use super::{check_camp, folk, Camp, CampMob, CreatureLooks, EncounterError, EncountersFile};
use serde::Deserialize;
use solvane_areas::dungeon::{Beat, DelvePlan, PieceKind, Warren};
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

/// Delve encounter table keyed by theme (`data/encounters.json` `delves`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DelveRecipe {
    sentries: Vec<Vec<String>>,
    packs: Vec<Vec<String>>,
    key_guards: Vec<Vec<String>>,
    climax: String,
    climax_adds: Vec<String>,
}

impl EncountersFile {
    /// Resolve authored dungeons, starter hollows, and mid-level delves at load time.
    /// The generated guardian gets a stable save key independent of room count.
    pub fn dungeon_camps(
        &self,
        w: &Warren,
        rules: &Rules,
        looks: &CreatureLooks,
    ) -> Result<Vec<Camp>, EncounterError> {
        if let Some(d) = w.delve() {
            return self.delve_camps(w, d, rules, looks);
        }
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

    fn delve_camps(
        &self,
        w: &Warren,
        delve: &DelvePlan,
        rules: &Rules,
        looks: &CreatureLooks,
    ) -> Result<Vec<Camp>, EncounterError> {
        let recipe = self.delves.get(&delve.theme).ok_or_else(|| {
            EncounterError(format!(
                "{}: no delve encounter recipe for {}",
                w.id(),
                delve.theme
            ))
        })?;
        let mut camps = Vec::new();
        let [lo_lv, hi_lv] = delve.levels;
        let clamp_level = |id: &str, target: u32| -> Result<u32, EncounterError> {
            if let Ok(boss) = rules.boss(id) {
                return Ok(boss.level);
            }
            let c = rules
                .creature(id)
                .map_err(|e| EncounterError(e.to_string()))?;
            Ok(target.clamp(c.levels[0], c.levels[1]))
        };

        for room in &delve.rooms {
            // Leave the entrance vestibule and upper gallery overlook clear so
            // the player can sight the goal/hall before engaging.
            if matches!(
                room.beat,
                Beat::Entrance | Beat::Foreshadow | Beat::Safe | Beat::Exit
            ) {
                continue;
            }
            let [x, y, z] = room.center;
            let yaw = (delve.rooms[0].center[0] - x).atan2(delve.rooms[0].center[2] - z);
            let (id, mobs) = match room.beat {
                Beat::Climax => {
                    let boss_lv = clamp_level(&recipe.climax, hi_lv)?;
                    let mut list = vec![CampMob {
                        creature: recipe.climax.clone(),
                        level: boss_lv,
                        at: [0.0, 0.0],
                        yaw_deg: yaw.to_degrees(),
                        role: folk(),
                        perch_y: None,
                    }];
                    if !recipe.climax_adds.is_empty() {
                        let pick = (engine::rng::mix64(delve.seed ^ 0xc1a5)
                            % recipe.climax_adds.len() as u64)
                            as usize;
                        let add = &recipe.climax_adds[pick];
                        let add_lv = clamp_level(add, hi_lv.saturating_sub(1).max(lo_lv))?;
                        let (sin, cos) = yaw.sin_cos();
                        list.push(CampMob {
                            creature: add.clone(),
                            level: add_lv,
                            at: [1.6 * cos, -1.6 * sin],
                            yaw_deg: yaw.to_degrees(),
                            role: folk(),
                            perch_y: None,
                        });
                    }
                    (format!("{}_guardian", w.id()), list)
                }
                beat => {
                    let (table, target_lv) = match beat {
                        Beat::Side => (&recipe.key_guards, hi_lv.saturating_sub(1).max(lo_lv)),
                        Beat::Build if room.id == 1 => (&recipe.sentries, lo_lv),
                        _ => (&recipe.packs, ((lo_lv + hi_lv) / 2).max(lo_lv)),
                    };
                    if table.is_empty() {
                        return Err(EncounterError(format!(
                            "{}: empty delve pack table for {:?}",
                            w.id(),
                            beat
                        )));
                    }
                    let pick = (engine::rng::mix64(delve.seed ^ (room.id as u64 + 17))
                        % table.len() as u64) as usize;
                    let group = &table[pick];
                    let mut list = Vec::with_capacity(group.len());
                    for creature in group {
                        let lv = clamp_level(creature, target_lv)?;
                        list.push(CampMob {
                            creature: creature.clone(),
                            level: lv,
                            at: [0.0, 0.0],
                            yaw_deg: yaw.to_degrees(),
                            role: folk(),
                            perch_y: None,
                        });
                    }
                    if list.len() == 2 {
                        let (sin, cos) = yaw.sin_cos();
                        for (m, dx) in list.iter_mut().zip([-1.2, 1.2]) {
                            m.at = [dx * cos, -dx * sin];
                        }
                    }
                    (format!("{}_{}", w.id(), room.piece_id), list)
                }
            };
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
                named: vec![],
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
                    let mut ctx = rules.drop_context(id, l, true).unwrap();
                    assert!(ctx.dungeon);
                    ctx.looter_class = Some("wizard".into());
                    // Both a regular guardian and its named replacement pay on repeat.
                    for seed in 0..4 {
                        assert!(!rules.roll_drop(&ctx, seed).unwrap().items.is_empty(), "{id}");
                    }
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

    #[test]
    fn delve_rosters_build_valid_camps_for_all_three_delves() {
        let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
        let rules = Rules::load(&data).unwrap();
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let book = EncountersFile::load(&data.join("encounters.json")).unwrap();
        let delves = Warren::delves_flat(&data.join("world/veridia/delves.json"), 55.0).unwrap();
        assert_eq!(delves.len(), 3);

        for (delve, expected_boss, expected_lv) in [
            (&delves[0], "cistern_warden", 12),
            (&delves[1], "basalt_matriarch", 17),
            (&delves[2], "reliquary_warden", 23),
        ] {
            let camps = book.dungeon_camps(delve, &rules, &looks).unwrap();
            let ctx = rules.drop_context(expected_boss, expected_lv, true).unwrap();
            for seed in 0..8 {
                assert!(!rules.roll_drop(&ctx, seed).unwrap().items.is_empty(), "{expected_boss}");
            }
            assert!(camps.len() >= 4, "{}: expected >= 4 camps", delve.id());
            let climax_id = format!("{}_guardian", delve.id());
            let climax = camps
                .iter()
                .find(|c| c.id == climax_id)
                .unwrap_or_else(|| panic!("missing climax camp {climax_id}"));
            assert!(
                climax
                    .mobs
                    .iter()
                    .any(|m| m.creature == expected_boss && m.level == expected_lv),
                "{}: missing guardian {expected_boss} Lv {expected_lv}",
                delve.id()
            );
        }
    }
}
