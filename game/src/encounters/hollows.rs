//! Dungeon inhabitants are ordinary validated camps. The host owns waking,
//! named replacement, drops, group credit and respawn for all of them.
use super::{
    check_camp, folk, Camp, CampMob, CreatureLooks, EncounterError, EncountersFile, Patrol,
};
use serde::Deserialize;
use solvane_areas::dungeon::{Beat, DelvePlan, HollowRole, PieceKind, Warren};
use solvane_base::flat::{self, Frame, Turn};
use solvane_rules::Rules;

mod corridor;

/// At most one social group per chamber. Mutate only via EncountersFile::dungeon_camps.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Recipe {
    sentries: Vec<Vec<String>>,
    packs: Vec<Vec<String>>,
    ambush: [String; 2],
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
    /// The main approach is patrolled across the chamber's local width.
    #[serde(default)]
    patrol_build: bool,
    climax: String,
    climax_adds: Vec<String>,
}

/// Keep the entire file in the central 3.2 m left clear by chamber dressing.
/// Slots travel with the file, so a pair walks abreast even after turning.
fn room_patrol(mobs: &mut [CampMob], yaw: f32, y: f32) -> Result<Patrol, EncounterError> {
    let spread = match mobs.len() {
        1 => 0.,
        2 => 1.15,
        _ => {
            return Err(EncounterError(
                "a room patrol needs one or two walkers".into(),
            ))
        }
    };
    for (m, right) in mobs.iter_mut().zip([-spread, spread]) {
        m.at = [right, 0.];
        m.yaw_deg = 0.;
    }
    let (sin, cos) = yaw.sin_cos();
    let across = |u: f32| [u * cos, -u * sin];
    Ok(Patrol {
        route: vec![across(-2.6), across(2.6)],
        floors: Some(vec![y, y]),
        pause_s: [1., 3.],
    })
}

/// The rooms a delve leaves without a camp: the way in, the overlook, a
/// rest and the way out.
fn quiet_beat(b: Beat) -> bool {
    matches!(b, Beat::Entrance | Beat::Foreshadow | Beat::Safe | Beat::Exit)
}

/// Where a hollow's groups stand: every room but a quiet one.
fn hollow_homes(h: &solvane_areas::dungeon::Hollow, rooms: &[([f32; 3], &String)]) -> Vec<[f32; 3]> {
    (rooms.iter().enumerate())
        .filter(|(i, _)| h.room_role(*i) != HollowRole::Quiet)
        .map(|(_, (at, _))| *at)
        .collect()
}

/// The way in to room `i` of a hollow: the tunnel from it toward the
/// entrance (to a room before it), with the room it leads to.
fn way_in(w: &Warren, rooms: &[([f32; 3], &String)], i: usize) -> Option<([f32; 3], Vec<[f32; 3]>)> {
    let at = rooms[i].0;
    w.file().pieces.iter().find_map(|piece| {
        let PieceKind::Tunnel { points, .. } = &piece.kind else {
            return None;
        };
        let (p, q) = (*points.first()?, *points.last()?);
        let (toward, way) = if p == at {
            (q, points.clone())
        } else if q == at {
            (p, points.iter().rev().copied().collect())
        } else {
            return None;
        };
        if i != 0 && !rooms[..i].iter().any(|(r, _)| *r == toward) {
            return None;
        }
        Some((toward, way))
    })
}

/// A hollow pack's walk out along its way in, turning short of the room it
/// leads to and of any other group.
fn walk_way_in(
    w: &Warren,
    incoming: Option<&([f32; 3], Vec<[f32; 3]>)>,
    (homes, keep_off): (&[[f32; 3]], f32),
    at: [f32; 3],
    mobs: &mut [CampMob],
) -> Option<Patrol> {
    let (toward, way) = incoming?;
    let r = chamber_radius(w, *toward);
    let far =
        |p: [f32; 3]| flat::dist(p, toward) < r || corridor::near_another(homes, at, p, keep_off);
    corridor::walk(w, way, far, at, mobs)
}

/// How far a chamber reaches from its middle (its larger half size).
fn chamber_radius(w: &Warren, at: [f32; 3]) -> f32 {
    w.file()
        .pieces
        .iter()
        .find_map(|p| match &p.kind {
            PieceKind::Chamber { at: c, size, .. } if *c == at => Some(size[0].max(size[2])),
            _ => None,
        })
        .unwrap_or(0.0)
}

/// How many of a delve's packs walk a passage (the rest keep their rooms).
const DELVE_WALKS: usize = 2;

/// A delve pack that walks out of its room along an open passage to the
/// doorway of the next room that is not the way in or a rest, and back.
/// It turns short of a hazard or a sump on the way, and before it could pull
/// another home in.
fn delve_walk(
    w: &Warren,
    delve: &DelvePlan,
    room: &solvane_areas::dungeon::DelveRoom,
    (homes, keep_off): (&[[f32; 3]], f32),
    mobs: &mut [CampMob],
) -> Option<Patrol> {
    use solvane_areas::dungeon::LinkKind;
    delve.passages.iter().find_map(|p| {
        if p.kind != LinkKind::Open || (p.a != room.id && p.b != room.id) || p.points.len() < 2 {
            return None;
        }
        let other = &delve.rooms[if p.a == room.id { p.b } else { p.a }];
        if quiet_beat(other.beat) {
            return None;
        }
        let near = |q: [f32; 3], c: [f32; 3]| flat::dist(q, c);
        let mut way = p.points.clone();
        if near(way[0], room.center) > near(way[way.len() - 1], room.center) {
            way.reverse();
        }
        let far = |q: [f32; 3]| {
            let [lx, lz] = Frame::new(other.center, other.yaw_deg).to_own(q);
            (lx.abs() < other.half[0] && lz.abs() < other.half[2])
                || delve.hazards.iter().any(|h| near(q, h.center) < h.radius_m + 1.0)
                || delve.sumps.iter().any(|s| near(q, s.center) < s.radius_m + 1.0)
                || corridor::near_another(homes, room.center, q, keep_off)
        };
        corridor::walk(w, &way, far, room.center, mobs)
    })
}

fn room_key(w: &Warren, room: &str, guardian: bool) -> String {
    format!("{}_{}", w.id(), if guardian { "guardian" } else { room })
}

impl EncountersFile {
    /// Save keys and locations from room geometry alone. The gateway, GM map
    /// and population index can locate an encounter without rolling its pack.
    pub fn room_pins(w: &Warren) -> Vec<(String, [f32; 3])> {
        if !w.rolled() {
            return Vec::new();
        }
        if let Some(d) = w.delve() {
            return d.rooms.iter().filter(|r| !quiet_beat(r.beat)).map(|r| {
                (room_key(w, &r.piece_id, r.beat == Beat::Climax), r.center)
            }).collect();
        }
        let Some(h) = w.hollow() else { return Vec::new() };
        w.file().pieces.iter().filter_map(|piece| match &piece.kind {
            PieceKind::Chamber { at, .. } => Some((*at, &piece.id)),
            _ => None,
        }).enumerate().filter_map(|(i,(at,id))| {
            let role = h.room_role(i);
            (role != HollowRole::Quiet).then(|| (room_key(w,id,role == HollowRole::Keeper),at))
        }).collect()
    }

    /// Resolve authored dungeons (caves with a file of their own among them), starter hollows and mid-level delves on demand.
    /// The generated guardian gets a stable save key independent of room count.
    pub fn dungeon_camps(
        &self,
        w: &Warren,
        rules: &Rules,
        looks: &CreatureLooks,
    ) -> Result<Vec<Camp>, EncounterError> {
        if !w.rolled() {
            return self.camps(w.id(), rules, looks);
        }
        if let Some(d) = w.delve() {
            return self.delve_camps(w, d, rules, looks);
        }
        let Some(h) = w.hollow() else { return Ok(Vec::new()) };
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
        // A cave whose plan has no roaming pack still has one walker: its
        // first ward that finds room to walk its way in.
        let mut walker = (0..rooms.len()).any(|i| h.room_role(i) == HollowRole::Roam);
        let homes = hollow_homes(h, &rooms);
        let keep_off = corridor::keep_off(rules);
        // Breadth-first order from the generator puts the guardian in a
        // furthest room. Face the actual approach, including on branches.
        for (i, &([x, y, z], room)) in rooms.iter().enumerate() {
            // A quiet room has no camp. Save keys and rolls follow the original
            // room, never the number of occupied chambers before this one.
            let role = h.room_role(i);
            // Preserve the old penultimate room's roll for surviving wards.
            let salt = if i + 2 == rooms.len() {
                0
            } else {
                i as u64 + 1
            };
            let pack = recipe.pack(role, w.file().seed ^ salt, h.level, rules)?;
            if pack.is_empty() {
                continue;
            }
            let incoming = way_in(w, &rooms, i);
            let from = incoming
                .as_ref()
                .map(|(_, way)| way[1])
                .unwrap_or(w.file().site.yard.at);
            let yaw = (from[0] - x).atan2(from[2] - z);
            let finale = role == HollowRole::Keeper;
            let id = room_key(w, room, finale);
            let mut mobs = Vec::new();
            for (creature, level) in pack {
                mobs.push(CampMob {
                    creature: creature.into(),
                    level,
                    at: [0., 0.],
                    yaw_deg: yaw.to_degrees(),
                    role: folk(),
                    perch_y: None,
                    hangs: None,
                    from: None,
                });
            }
            // The dressing leaves the central 3.2 m clear. Work in the frame
            // of the incoming tunnel, even at the last bend of a side route.
            let turn = Turn::rad(yaw);
            let offset = |across: f32, along: f32| turn.to_world([across, along]);
            let mut patrol = None;
            match role {
                HollowRole::Ambush => {
                    let flank = if engine::rng::mix64(w.file().seed ^ i as u64) & 1 == 0 {
                        -2.35
                    } else {
                        2.35
                    };
                    for (m, along) in mobs.iter_mut().zip([-1.15, 1.15]) {
                        m.at = offset(flank, along);
                    }
                }
                HollowRole::Roam => {
                    // Out along the way in and back, where the carve gives
                    // room for it; otherwise to and fro across the room.
                    let walk = walk_way_in(w, incoming.as_ref(), (&homes, keep_off), [x, y, z], &mut mobs);
                    patrol = match walk {
                        Some(p) => Some(p),
                        None => Some(room_patrol(&mut mobs, yaw, y)?),
                    };
                }
                HollowRole::Ward if !walker => {
                    patrol = walk_way_in(w, incoming.as_ref(), (&homes, keep_off), [x, y, z], &mut mobs);
                    walker = patrol.is_some();
                    if !walker && mobs.len() == 2 {
                        for (m, across) in mobs.iter_mut().zip([-1.15, 1.15]) {
                            m.at = offset(across, 0.);
                        }
                    }
                }
                HollowRole::Watch | HollowRole::Ward if mobs.len() == 2 => {
                    for (m, across) in mobs.iter_mut().zip([-1.15, 1.15]) {
                        m.at = offset(across, 0.);
                    }
                }
                _ => {}
            }
            let camp = Camp {
                id,
                name: w.file().name.clone(),
                at: [x, z],
                y: Some(y),
                site: None,
                patrol,
                mobs,
                sleeps: true,
                front: None,
                side: None,
                crew: None,
                nest: None,
                active: vec![],
                named: if finale { vec![[1, 0]] } else { vec![] },
                watch: None,
                starter: false,
                window: None,
                poses_as: None,
                perches: vec![],
                roam: Vec::new(),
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

        let mut walking = 0;
        let homes: Vec<[f32; 3]> = delve.rooms.iter().filter(|r| !quiet_beat(r.beat)).map(|r| r.center).collect();
        for room in &delve.rooms {
            // Leave the entrance vestibule and upper gallery overlook clear so
            // the player can sight the goal/hall before engaging.
            if quiet_beat(room.beat) {
                continue;
            }
            let [x, y, z] = room.center;
            let yaw = (delve.rooms[0].center[0] - x).atan2(delve.rooms[0].center[2] - z);
            let (id, mut mobs) = match room.beat {
                Beat::Climax => {
                    let boss_lv = clamp_level(&recipe.climax, hi_lv)?;
                    let mut list = vec![CampMob {
                        creature: recipe.climax.clone(),
                        level: boss_lv,
                        at: [0.0, 0.0],
                        yaw_deg: yaw.to_degrees(),
                        role: folk(),
                        perch_y: None,
                        hangs: None,
                        from: None,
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
                            hangs: None,
                            from: None,
                        });
                    }
                    (room_key(w, &room.piece_id, true), list)
                }
                beat => {
                    let (table, target_lv) = match beat {
                        Beat::Side => (&recipe.key_guards, hi_lv.saturating_sub(1).max(lo_lv)),
                        // A safe overlook can occupy room 1. Follow the encounter
                        // tag so the first fight still uses the entrance tier.
                        Beat::Build if delve.graph.rooms[room.id].tags.iter().any(|t| t == "sentries") => {
                            (&recipe.sentries, lo_lv)
                        }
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
                            hangs: None,
                            from: None,
                        });
                    }
                    if list.len() == 2 {
                        let (sin, cos) = yaw.sin_cos();
                        for (m, dx) in list.iter_mut().zip([-1.2, 1.2]) {
                            m.at = [dx * cos, -dx * sin];
                        }
                    }
                    (room_key(w, &room.piece_id, false), list)
                }
            };
            let patrol = if room.beat == Beat::Build && recipe.patrol_build {
                Some(room_patrol(&mut mobs, room.yaw_deg.to_radians(), y)?)
            } else {
                let walks = walking < DELVE_WALKS && matches!(room.beat, Beat::Build | Beat::Reveal);
                let walk = walks.then(|| delve_walk(w, delve, room, (&homes, corridor::keep_off(rules)), &mut mobs)).flatten();
                walking += usize::from(walk.is_some());
                walk
            };
            // Only a wholly nocturnal side group sleeps by day. Neither a
            // mixed group nor the climactic guardian can disappear at dawn.
            let active = if room.beat == Beat::Side
                && mobs
                    .iter()
                    .all(|m| rules.creature(&m.creature).is_ok_and(|c| c.night_only))
            {
                vec!["night".into()]
            } else {
                vec![]
            };
            let camp = Camp {
                id,
                name: w.file().name.clone(),
                at: [x, z],
                y: Some(y),
                patrol,
                mobs,
                sleeps: true,
                active,
                ..Camp::empty()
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
        role: HollowRole,
        seed: u64,
        level: u32,
        rules: &Rules,
    ) -> Result<Vec<(&'a str, u32)>, EncounterError> {
        let choices = match role {
            HollowRole::Quiet => return Ok(Vec::new()),
            HollowRole::Keeper => return self.keeper(level, rules),
            HollowRole::Watch => &self.sentries,
            HollowRole::Roam => &self.packs,
            HollowRole::Ward => &self.wards,
            HollowRole::Ambush => {
                // Only the leader gets the extra level.
                let [lead, escort] = &self.ambush;
                let def = rules
                    .creature(lead)
                    .map_err(|e| EncounterError(e.to_string()))?;
                return Ok(vec![
                    (lead.as_str(), (level + 1).min(def.levels[1])),
                    (escort.as_str(), level),
                ]);
            }
        };
        if choices.is_empty() {
            return Err(EncounterError(format!(
                "{}: empty pack table",
                self.guardian
            )));
        }
        let index = (engine::rng::mix64(seed) % choices.len() as u64) as usize;
        let pack = &choices[index];
        if !(1..=2).contains(&pack.len()) {
            return Err(EncounterError(format!(
                "{}: one or two defenders per group",
                self.guardian
            )));
        }
        Ok(pack.iter().map(|id| (id.as_str(), level)).collect())
    }

    fn keeper(&self, level: u32, rules: &Rules) -> Result<Vec<(&str, u32)>, EncounterError> {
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
        Ok(vec![(&self.guardian, level), (id, l)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_rules::loot::DropShare;
    use std::collections::BTreeSet;

    #[test]
    fn hollow_rosters_cover_every_tier_and_named_rewards_are_personal() {
        let data = solvane_base::repo::data();
        let rules = solvane_rules::test_rules();
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let book = EncountersFile::load(&data.join("encounters.json")).unwrap();
        let mut elements = BTreeSet::new();
        for r in book.hollows.values() {
            for group in r
                .sentries
                .iter()
                .chain(&r.packs)
                .chain(&r.wards)
                .map(Vec::as_slice)
                .chain([r.ambush.as_slice()])
            {
                assert!((1..=2).contains(&group.len()));
                for id in group {
                    let creature = rules.creature(id).unwrap();
                    assert!(creature.levels[0] <= 3 && creature.levels[1] >= 7);
                    for model in looks.models_of(id).unwrap() {
                        // The old elemental art lives on as these mobs.
                        if [
                            "creature_earth_elemental",
                            "creature_kiln_spark",
                            "creature_meltwater_shade",
                            "creature_vault_gale",
                        ]
                        .contains(&model.as_str())
                        {
                            elements.insert(model);
                        }
                    }
                }
            }
            for level in 3..=7 {
                let fin = r.pack(HollowRole::Keeper, 0, level, &rules).unwrap();
                for &(id, l) in &fin {
                    looks.models_of(id).unwrap();
                    let mut ctx = rules.drop_context(id, l, true).unwrap();
                    assert!(ctx.dungeon);
                    ctx.looter_class = Some("wizard".into());
                    // Both a regular guardian and its named replacement pay on repeat.
                    for seed in 0..4 {
                        assert!(
                            !rules.loot(&solvane_rules::LootSource::Kill(&ctx), seed).unwrap().items.is_empty(),
                            "{id}"
                        );
                    }
                }
                let (id, l) = fin[1];
                let mut ctx = rules.drop_context(id, l, true).unwrap();
                ctx.first_kill = true;
                ctx.share = DropShare::SeededOnly;
                let loot = rules.loot(&solvane_rules::LootSource::Kill(&ctx), 79).unwrap();
                assert_eq!(loot.items.len(), 1, "{id}");
                assert!(loot.items[0].aspect.is_some());
            }
        }
        assert_eq!(elements.len(), 4);
    }

    /// Oona Fizz sends a player after two kiln sparks in Boiler Sink.
    #[test]
    fn boiler_sink_holds_the_sparks_of_the_whistling_kettle() {
        let data = solvane_base::repo::data();
        let book = EncountersFile::load(&data.join("encounters.json")).unwrap();
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let sites = Warren::hollows_flat(&data.join("world/veridia/hollows.json"), 55.).unwrap();
        let sink = sites.iter().find(|w| w.id() == "boiler_sink").unwrap();
        let camps = book.dungeon_camps(sink, solvane_rules::test_rules(), &looks).unwrap();
        let sparks = camps.iter().flat_map(|c| &c.mobs).filter(|m| m.creature == "kiln_spark");
        assert!(sparks.count() >= 2);
    }

    /// A vent that burns enemies spares whoever is not in a fight, and that must
    /// never show: nobody stands, sleeps or walks a round in one.
    #[test]
    fn nobody_lives_in_the_steam() {
        let data = solvane_base::repo::data();
        let mut seen = 0;
        for file in std::fs::read_dir(data.join("dungeons")).unwrap().map(|f| f.unwrap().path()) {
            if !std::fs::read_to_string(&file).unwrap().contains("\"foes\"") {
                continue;
            }
            let id = file.file_stem().unwrap().to_str().unwrap().to_string();
            let warren = Warren::load(&data.join("dungeons"), &id).unwrap();
            let camps = EncountersFile::place(&data, &id).unwrap();
            for vent in warren.fittings.hazards.iter().filter(|h| h.foes_per_tick.is_some()) {
                seen += 1;
                let clear = |at: [f32; 2]| flat::dist(at, vent.center) > vent.radius_m + 0.5;
                for camp in camps.iter().filter(|c| c.y.is_none_or(|y| (y - vent.center[1]).abs() < 3.0)) {
                    let on = |p: [f32; 2]| [camp.at[0] + p[0], camp.at[1] + p[1]];
                    assert!(clear(camp.at) && camp.mobs.iter().all(|m| clear(on(m.at))), "{} stands in {}", camp.id, vent.id);
                    for leg in camp.patrol.iter().flat_map(|p| p.route.windows(2)) {
                        let (near, _) = flat::to_line(vent.center, on(leg[0]), on(leg[1]));
                        assert!(near > vent.radius_m + 0.5, "{} walks through {}", camp.id, vent.id);
                    }
                }
            }
        }
        assert!(seen > 0);
    }

    #[test]
    #[ignore = "slow: 140 ms at opt-level 0 since the walkers' walks are tried on the carve (2026-12-20)"]
    fn hollow_camps_follow_the_route_without_renumbering_saves() {
        use HollowRole::*;
        let data = solvane_base::repo::data();
        let rules = solvane_rules::test_rules();
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let book = EncountersFile::load(&data.join("encounters.json")).unwrap();
        let sites = Warren::hollows_flat(&data.join("world/veridia/hollows.json"), 55.).unwrap();
        let mut patterns = BTreeSet::new();
        for (site, rare) in [
            ("saltwick_cut", "pennywick"),
            ("bellkeepers_rest", "lady_morren"),
            ("the_copper_lode", "keel_nine_nails"),
            ("silkroot_grotto", "bellspindle"),
            ("silk_salt", "bellspindle"),
            ("greybough_deep", "heatherback"),
            ("the_ash_vault", "senn_ash_clad"),
            ("emberweb_rift", "red_whorl"),
        ] {
            let w = sites.iter().find(|w| w.id() == site).unwrap();
            let h = w.hollow().unwrap();
            let camps = book.dungeon_camps(w, &rules, &looks).unwrap();
            assert_eq!(EncountersFile::room_pins(w), camps.iter().map(|c|
                (c.id.clone(), [c.at[0], c.y.unwrap(), c.at[1]])).collect::<Vec<_>>());
            assert!(camps.len() >= 2, "{site}");
            let mut pattern = vec![];
            let mut occupied = camps.iter();
            let rooms = w.file().pieces.iter().filter_map(|p| match &p.kind {
                PieceKind::Chamber { at, .. } => Some((*at, &p.id)),
                _ => None,
            });
            for (i, ([x, y, z], room)) in rooms.enumerate() {
                let role = h.room_role(i);
                if role == Quiet {
                    pattern.push(None);
                    continue;
                }
                let camp = occupied.next().unwrap();
                let key = if role == Keeper {
                    "guardian"
                } else {
                    room.as_str()
                };
                assert_eq!(camp.id, format!("{site}_{key}"));
                assert_eq!(camp.at, [x, z]);
                assert_eq!(camp.y, Some(y));
                // A roaming pack always moves; a cave with none sends one
                // ward walking its way in.
                assert!(role != Roam || camp.patrol.is_some(), "{site} {room}");
                assert!(camp.patrol.is_none() || matches!(role, Roam | Ward), "{site} {room}");
                assert!(camp.sleeps && camp.out(0., 0.) && camp.out(12., 0.));
                pattern.push(Some((
                    camp.patrol.is_some(),
                    camp.mobs[0].level > h.level,
                    camp.mobs.len(),
                )));
                if role == Keeper {
                    assert_eq!(camp.named, [[1, 0]]);
                    assert_eq!(camp.mobs[0].creature, book.hollows[&h.theme].guardian);
                    assert_eq!(camp.mobs[1].creature, rare);
                } else {
                    assert!(camp.named.is_empty());
                }
                let clear = |[u, v]: [f32; 2]| {
                    assert!(u.hypot(v) < 3.2, "{site} {room}");
                    let floor = w.floor_below([x + u, y + 2., z + v], 8.).unwrap();
                    assert!((floor - y).abs() < 1., "{site} {room}");
                };
                let walks = camp.patrol.as_ref().is_some_and(|p| p.route[0] == [0., 0.]);
                for mob in camp.mobs.iter().filter(|_| !walks) {
                    clear(mob.at);
                }
                if let Some(p) = camp.patrol.as_ref().filter(|_| walks) {
                    // Out along a passage and back, in file, on the carved floor.
                    let floors = p.floors.as_ref().unwrap();
                    assert_eq!(floors.len(), p.route.len());
                    assert!((floors[0] - y).abs() < 0.5, "{site} {room}");
                    let len: f32 = p.route.windows(2).map(|q| flat::dist(q[0], q[1])).sum();
                    assert!(len >= 8., "{site} {room}");
                    for (i, mob) in camp.mobs.iter().enumerate() {
                        assert_eq!(mob.at, [0., i as f32 * 2.2]);
                    }
                    for (q, f) in p.route.iter().zip(floors) {
                        let floor = w.floor_below([x + q[0], f + 1.5, z + q[1]], 3.).unwrap();
                        assert!((floor - f).abs() < 0.05, "{site} {room}");
                    }
                } else if let Some(p) = &camp.patrol {
                    for mob in &camp.mobs {
                        for model in looks.models_of(&mob.creature).unwrap() {
                            assert!(looks.models[model].walk_mps > 0.);
                        }
                    }
                    assert_eq!(p.floors.as_deref(), Some([y, y].as_slice()));
                    assert_eq!(p.route.len(), 2);
                    assert_eq!(p.route[1], p.route[0].map(|v| -v));
                    for &[u, v] in &p.route {
                        let span = u.hypot(v);
                        assert!(span > 2.);
                        clear([u, v]);
                        for mob in &camp.mobs {
                            let [right, behind] = mob.at;
                            assert_eq!(behind, 0.);
                            clear([u - v * right / span, v + u * right / span]);
                        }
                    }
                }
                if role == Ambush {
                    let [a, b] = camp.mobs.as_slice() else {
                        panic!("{site}")
                    };
                    assert_eq!((a.level, b.level), (h.level + 1, h.level));
                    // Both on one flank, with room between them.
                    assert!(a.at[0] * b.at[0] + a.at[1] * b.at[1] > 0.);
                    assert!(flat::dist(a.at, b.at) > 2.);
                }
            }
            assert!(occupied.next().is_none());
            assert_eq!(camps.last().unwrap().id, format!("{site}_guardian"));
            assert!(
                patterns.insert((&h.theme, pattern)),
                "repeated encounters at {site}"
            );
            // No neighbouring home or patrol can start a social pull. A
            // walker turns before its pull reaches another home.
            let social = &rules.ai.social;
            for (i, a) in camps.iter().enumerate() {
                for b in &camps[..i] {
                    let distance = flat::dist(a.at, b.at);
                    assert!(distance - 2. * 3.2 > social.link_radius.max(social.help_call.radius));
                }
                let Some(p) = &a.patrol else { continue };
                for b in camps.iter().filter(|b| b.id != a.id) {
                    for q in &p.route {
                        let at = [a.at[0] + q[0], a.at[1] + q[1]];
                        let distance = flat::dist(at, b.at);
                        assert!(
                            distance >= social.link_radius + 3.2 - 0.6,
                            "{} by {}",
                            a.id,
                            b.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "slow: 100 to 140 ms on a cloud container (2026-12-20)"]
    fn delve_rosters_build_valid_camps_for_each_delve() {
        let data = solvane_base::repo::data();
        let rules = solvane_rules::test_rules();
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let book = EncountersFile::load(&data.join("encounters.json")).unwrap();
        let delves = Warren::delves_flat(&data.join("world/veridia/delves.json"), 55.0).unwrap();
        let guardians = [
            ("amber_weir_cistern", "cistern_warden", 12),
            ("korrath_basalt_sump", "basalt_matriarch", 17),
            ("ash_censer_reliquary", "reliquary_warden", 23),
            ("old_mariners_barrow_delve", "bosun_haldrick", 9),
            ("drowned_dynamo", "old_overtime", 15),
            ("the_sunken_lens", "saar_the_lamplighter", 12),
        ];
        assert_eq!(delves.len(), guardians.len());

        for (site, expected_boss, expected_lv) in guardians {
            let delve = delves.iter().find(|w| w.id() == site).unwrap();
            let camps = book.dungeon_camps(delve, &rules, &looks).unwrap();
            assert_eq!(EncountersFile::room_pins(delve), camps.iter().map(|c|
                (c.id.clone(), [c.at[0], c.y.unwrap(), c.at[1]])).collect::<Vec<_>>());
            let ctx = rules
                .drop_context(expected_boss, expected_lv, true)
                .unwrap();
            for seed in 0..8 {
                assert!(
                    !rules.loot(&solvane_rules::LootSource::Kill(&ctx), seed).unwrap().items.is_empty(),
                    "{expected_boss}"
                );
            }
            if site == "old_mariners_barrow_delve" {
                check_ship_burial(delve, &camps, &rules);
            } else if site == "drowned_dynamo" {
                assert_eq!(camps.len(), 5);
                for (id, tier) in [(2, 10), (4, 12), (3, 14), (5, 14)] {
                    let camp = camps.iter().find(|c| c.id == format!("{site}_room_{id}")).unwrap();
                    assert!(camp.mobs.iter().all(|m| m.level == tier), "room {id}");
                }
            } else {
                assert!(camps.len() >= 4, "{}: expected >= 4 camps", delve.id());
            }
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

    fn check_ship_burial(w: &Warren, camps: &[Camp], rules: &Rules) {
        let plan = w.delve().unwrap();
        let camp_at = |beat| {
            let room = plan.rooms.iter().find(|r| r.beat == beat).unwrap();
            let [x, y, z] = room.center;
            let camp = camps
                .iter()
                .find(|c| c.at == [x, z] && c.y == Some(y))
                .unwrap();
            (room, camp)
        };
        // One patrol, one optional wisp, one guardian. No pack on the shelf,
        // at the grille or between the reward and the return lever.
        assert_eq!(camps.len(), 3);
        let (room, watch) = camp_at(Beat::Build);
        let patrol = watch.patrol.as_ref().unwrap();
        assert_eq!(watch.mobs.len(), 2);
        assert!(watch.mobs.iter().all(|m| m.creature == "ivory_skeleton"));
        assert_eq!(
            patrol.floors.as_deref(),
            Some([room.center[1]; 2].as_slice())
        );
        let [sin, cos] = flat::toward(room.yaw_deg);
        for &[dx, dz] in &patrol.route {
            assert!((dx * sin + dz * cos).abs() < 0.001);
            for m in &watch.mobs {
                let x = room.center[0] + dx + m.at[0] * sin;
                let z = room.center[2] + dz + m.at[0] * cos;
                let floor = w.floor_below([x, room.center[1] + 2., z], 8.).unwrap();
                assert!((floor - room.center[1]).abs() < 1.);
            }
        }
        let (_, side) = camp_at(Beat::Side);
        assert_eq!(side.mobs.len(), 1);
        assert_eq!(side.mobs[0].creature, "grave_wisp");
        assert!(side.out(0., 0.) && !side.out(12., 0.));
        let (_, keeper) = camp_at(Beat::Climax);
        assert_eq!(keeper.mobs.len(), 1);
        for c in [watch, keeper] {
            assert!(c.out(0., 0.) && c.out(12., 0.) && c.named.is_empty());
        }
        let mut ctx = rules
            .drop_context(&keeper.mobs[0].creature, 9, true)
            .unwrap();
        ctx.first_kill = true;
        ctx.share = DropShare::SeededOnly;
        let loot = rules.loot(&solvane_rules::LootSource::Kill(&ctx), 79).unwrap();
        assert_eq!(loot.items.len(), 1);
        assert_eq!(loot.items[0].seeded.as_deref(), Some("haldrick_tide_ring"));
    }
}

