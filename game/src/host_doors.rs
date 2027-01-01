//! What happens when a dungeon door is worked: the blows it takes, what it says, whom it
//! lets loose, and the ones that were no doors. What each door asks is its
//! [`DoorSpec`](solvane_areas::dungeon::DoorSpec), in the dungeon's file.
use super::*;
use solvane_areas::dungeon::{blow_mark, slain_mark};

impl Host {
    /// Whether the mimic that posed as `door` was killed.
    pub(in crate::host) fn mimic_is_slain(&self, door: &str) -> bool {
        self.mechanism_open(&slain_mark(door))
    }

    /// `who` works the door `id`, which lets them.
    pub(super) fn work_door(&mut self, who: PlayerId, id: &str) {
        if self.work_shutting(who, id) {
            return;
        }
        let Some(Action::ProgressDoor { spec, .. }) = self.mechanisms.by_id.get(id).map(|m| &m.action) else {
            return;
        };
        let (needed, look) = (spec.blows(), spec.look);
        // The blows struck so far stay in the world's list, so they are shared and saved.
        let struck = (1..needed).take_while(|&n| self.mechanism_open(&blow_mark(id, n))).count() as u8;
        if struck + 1 < needed {
            self.restore_fixtures(&[blow_mark(id, struck + 1)]);
            self.emit(Event::DoorStruck { who, id: id.into(), look });
            return;
        }
        self.door_opens(id, Some(who));
        self.quest_items(who);
    }

    /// The door `id` opens for good, by `who` or by itself.
    pub(super) fn door_opens(&mut self, id: &str, who: Option<PlayerId>) {
        let Some(Action::ProgressDoor { spec, .. }) = self.mechanisms.by_id.get(id).map(|m| &m.action) else {
            return;
        };
        let words = spec.says.clone();
        self.door_gives(id, who, words);
    }

    /// The door `id` opens for good, and the party reads `words` (none if empty).
    pub(super) fn door_gives(&mut self, id: &str, who: Option<PlayerId>, words: String) {
        let Some(Action::ProgressDoor { spec, .. }) = self.mechanisms.by_id.get(id).map(|m| &m.action) else {
            return;
        };
        let (look, rouses) = (spec.look, spec.rouses.clone());
        let bites = matches!(spec.opens, DoorOpens::Mimic { .. });
        if self.was_opened(id) {
            let unit = who.and_then(|w| self.players.get(&w)).map(|p| p.unit);
            self.swing_door(id, solvane_rules::save::DoorStand::Open, unit);
            return;
        }
        self.bar_lifted(id);
        self.restore_fixtures(&[id.to_owned()]);
        self.emit(Event::DoorGave { who, id: id.into(), look, words, bites });
        let Some(who) = who else { return };
        let mimic = self.camps.iter().find(|c| c.poses_as.as_deref() == Some(id)).map(|c| c.id.clone());
        for camp in mimic.into_iter().chain(rouses) {
            self.rouse(&camp, who);
        }
    }

    /// The camps whose mimic was killed: nobody of theirs comes back.
    pub(in crate::host) fn slain_mimics(&self) -> Vec<usize> {
        let posing = self.camps.iter().enumerate().filter_map(|(i, c)| Some((i, c.poses_as.as_deref()?)));
        posing.filter(|(_, door)| self.mimic_is_slain(door)).map(|(i, _)| i).collect()
    }

    /// The door that the lever `id` works.
    pub(super) fn door_of_lever(&self, id: &str) -> Option<String> {
        self.mechanisms
            .leaves()
            .find(|m| matches!(m.action, Action::ProgressDoor { by_lever: true, .. }) && m.waits_for().is_some_and(|s| s == id))
            .filter(|m| !self.mechanism_open(&m.id))
            .map(|m| m.id.clone())
    }

    /// Everyone of camp `camp` who is up goes for `who`.
    fn rouse(&mut self, camp: &str, who: PlayerId) {
        let Some(&c) = self.camp_ids.get(camp) else {
            return crate::gnote!("nobody to rouse: camp {camp} is not here");
        };
        if self.camp_asleep(c) {
            self.wake_camp(c);
        }
        let Some(player) = self.players.get(&who).map(|p| p.unit) else {
            return;
        };
        for unit in self.camp_mobs.get(&c).cloned().unwrap_or_default() {
            if self.mobs.get(&unit).is_some_and(|m| !m.gone() && m.dead_since.is_none()) {
                self.fight.aggro(unit, player);
            }
        }
    }

    /// Whether camp `c` may be up: a mimic only from when its door was tried until it is killed.
    pub(in crate::host) fn mimic_out(&self, c: usize) -> bool {
        let door = self.camps.get(c).and_then(|c| c.poses_as.as_deref());
        door.is_none_or(|door| self.mechanism_open(door) && !self.mimic_is_slain(door))
    }

    /// A mimic that was killed does not come back, neither as a door nor out of one.
    pub(super) fn mimic_slain(&mut self, unit: solvane_rules::UnitId) {
        let camp = self.mobs.get(&unit).and_then(|m| self.camps.get(m.camp));
        if let Some(door) = camp.and_then(|c| c.poses_as.as_deref()) {
            let mark = slain_mark(door);
            self.restore_fixtures(&[mark]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camps;
    use crate::encounters::{Camp, CampMob, CreatureLooks};
    use crate::host::OpenGround;
    use crate::intent::Intent;
    use solvane_areas::dungeon::{DelveFixture, DoorLook, DoorSide, DoorSpec, FixtureKind, Warren};

    const DOOR: &str = "test_door";

    fn spec(opens: DoorOpens) -> DoorSpec {
        DoorSpec {
            opens,
            open: "Push".into(),
            shut: "It will not move".into(),
            says: "It moves".into(),
            look: DoorLook::Planks,
            ..DoorSpec::keyed(String::new(), String::new())
        }
    }

    /// A host with the door in front of the player, its front (+z) towards them.
    fn before(spec: &DoorSpec) -> (Host, PlayerId) {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Doors", vec![]);
        h.install_mechanism(Mechanism::door(DOOR, [0.; 3], 0., [2.8, 3.2], spec, false)).unwrap();
        let who = h.join("Ada", [0., 0., 1.4], 180.);
        h.take_events();
        (h, who)
    }

    fn work(h: &mut Host, who: PlayerId) -> Vec<Event> {
        h.apply_intent(who, Intent::Interact(DOOR.into()));
        h.take_events().into_iter().map(|e| e.event).collect()
    }

    fn camp(h: &mut Host, id: &str, poses_as: Option<&str>) {
        static LOOKS: std::sync::OnceLock<CreatureLooks> = std::sync::OnceLock::new();
        let looks = LOOKS.get_or_init(|| CreatureLooks::load(&crate::game_root().join("../data/looks/creatures.json")).unwrap());
        let mob = |x: f32| CampMob {
            creature: "redjaw_pup".into(),
            level: 3,
            at: [x, 0.],
            yaw_deg: 0.,
            role: "folk".into(),
            perch_y: None,
            hangs: None,
            statue: None, lies: None,
            from: None,
        };
        let mut c = Camp::evicted();
        c.id = id.into();
        c.name = id.into();
        c.at = [0., -4.];
        c.y = Some(0.);
        c.sleeps = true;
        c.poses_as = poses_as.map(str::to_owned);
        c.mobs = vec![mob(-1.), mob(1.)];
        camps::spawn(h, vec![c], looks, |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
    }

    #[test]
    fn a_door_bolted_inside_says_so_in_its_own_words() {
        let (mut h, who) = before(&spec(DoorOpens::Hand { from: Some(DoorSide::Behind), blows: 1 }));
        assert_eq!(h.mechanism_hint(who), Some("It will not move"));
        assert!(work(&mut h, who).contains(&Event::DoorShut { who, words: "It will not move".into() }));
        assert!(!h.mechanism_open(DOOR));
        h.put_player(who, [0., 0., -1.4], 0.);
        assert_eq!(h.mechanism_hint(who), Some("Push"));
        assert!(work(&mut h, who).iter().any(|e| matches!(e, Event::DoorGave { words, .. } if words == "It moves")));
        assert!(h.mechanism_open(DOOR));
    }

    #[test]
    fn a_nailed_door_takes_its_blows_and_the_party_shares_them() {
        let (mut h, who) = before(&spec(DoorOpens::Hand { from: None, blows: 3 }));
        for _ in 0..2 {
            assert!(work(&mut h, who).iter().any(|e| matches!(e, Event::DoorStruck { .. })));
            assert!(!h.mechanism_open(DOOR));
        }
        let marks = h.opened_fixtures().to_vec();
        assert_eq!(marks, [blow_mark(DOOR, 1), blow_mark(DOOR, 2)]);
        work(&mut h, who);
        assert!(h.mechanism_open(DOOR));
    }

    #[test]
    fn a_lever_opens_its_door_by_itself() {
        let (mut h, who) = before(&spec(DoorOpens::Boss));
        h.install_mechanism(Mechanism::key_source("lever", [0., 0., 1.4], "Pull", "lever").pulled()).unwrap();
        let door = Mechanism::progress_door("far", [90., 0., 0.], 0., 2.8, 3.2, "lever", "lever").opened_by_lever("lever");
        h.install_mechanism(door).unwrap();
        h.apply_intent(who, Intent::Interact("lever".into()));
        assert!(h.mechanism_open("lever") && h.mechanism_open("far"));
        assert!(!h.mechanism_open(DOOR), "a door that waits for a boss opens for nobody");
    }

    #[test]
    fn opening_a_door_frees_the_mobs_behind_it() {
        let (mut h, who) = before(&DoorSpec { rouses: Some("behind".into()), ..spec(DoorOpens::Hand { from: None, blows: 1 }) });
        camp(&mut h, "behind", None);
        work(&mut h, who);
        let me = h.player(who).unwrap().unit;
        assert_eq!(h.mobs().count(), 2);
        assert!(h.mobs().all(|m| h.fight().unit(m.unit).target() == Some(me)));
    }

    #[test]
    fn a_mimic_waits_as_a_door_bites_once_and_never_comes_back() {
        let (mut h, who) = before(&spec(DoorOpens::Mimic { from: None }));
        camp(&mut h, "teeth", Some(DOOR));
        for _ in 0..40 {
            h.tick();
        }
        assert_eq!(h.mobs().count(), 0, "until somebody tries it, there is only a door");
        assert!(work(&mut h, who).iter().any(|e| matches!(e, Event::DoorGave { bites: true, .. })));
        let units: Vec<_> = h.mobs().map(|m| m.unit).collect();
        assert_eq!(units.len(), 2);
        let me = h.player(who).unwrap().unit;
        assert!(units.iter().all(|&u| h.fight().unit(u).target() == Some(me)));
        h.mimic_slain(units[0]);
        assert!(h.mechanism_open(&slain_mark(DOOR)));
        let c = h.camp_ids["teeth"];
        assert!(!h.mimic_out(c));
        assert_eq!(h.materialize_slot(c, 1), None, "neither its timer nor a later visit brings it back");
    }

    fn delves() -> serde_json::Value {
        let path = solvane_base::repo::data().join("world/veridia/delves.json");
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }

    /// Every door that somebody placed by hand in a dungeon of the game.
    fn doors_of_the_game() -> (Vec<std::sync::Arc<Warren>>, Vec<(usize, DelveFixture, DoorSpec)>) {
        let warrens: Vec<_> = Warren::load_all(&solvane_base::repo::data().join("dungeons")).unwrap().into_iter().map(std::sync::Arc::new).collect();
        let mut doors = vec![];
        for (i, w) in warrens.iter().enumerate() {
            for f in w.fixtures() {
                if let FixtureKind::ProgressDoor(spec) = &f.kind {
                    doors.push((i, f.clone(), spec.clone()));
                }
            }
        }
        (warrens, doors)
    }

    // Arnd, 2026-12-27: three dungeons in a row said the same sentence.
    // Over budget: it alone keeps the doors of the game from growing alike again, and proves that each opens.
    #[test]
    fn no_two_doors_of_the_game_say_the_same_and_each_opens_its_own_way() {
        let (warrens, doors) = doors_of_the_game();
        let mut said = std::collections::BTreeMap::new();
        for (_, f, spec) in &doors {
            for words in [&spec.shut, &spec.says].into_iter().filter(|w| !w.is_empty()) {
                assert_eq!(said.insert(words.clone(), f.id.clone()), None, "{} says what another door says: {words}", f.id);
            }
        }
        // The delves whose plan has a locked door name its words beside their seed.
        for d in delves()["sites"].as_array().unwrap() {
            let locked = matches!(d["archetype"].as_str(), Some("cistern" | "reliquary" | "dynamo"));
            assert_eq!(d.get("door").is_some(), locked, "{}: words for its locked door", d["id"]);
            for words in ["shut", "says"].iter().filter_map(|k| d["door"][k].as_str()) {
                assert_eq!(said.insert(words.into(), d["id"].to_string()), None, "{} says what another door says: {words}", d["id"]);
            }
        }
        // No one way, and no one look, may take over. The delves have their generator's, and a
        // hidden piece of wall is no door to whoever has not found it: any place may have several.
        // Nor do the houses of a street count, whose doors are shut on those who live there.
        let house = |s: &DoorSpec| s.bar.as_ref().is_some_and(|b| !b.lay.is_empty());
        let placed: Vec<_> = doors.iter().filter(|d| warrens[d.0].delve().is_none() && d.2.look != DoorLook::Wall && !house(&d.2)).collect();
        let share = |count: usize| count * 5 <= placed.len() * 2;
        // A gate one winds up at its winch is not a door one pushes.
        let ways: [fn(&DoorSpec) -> bool; 5] = [
            |d| matches!(d.opens, DoorOpens::Key { .. }),
            |d| matches!(d.opens, DoorOpens::Hand { blows: 1, .. }) && d.handle.is_none(),
            |d| d.handle.is_some(),
            |d| matches!(d.opens, DoorOpens::Hand { blows: 2.., .. }),
            |d| matches!(d.opens, DoorOpens::Boss | DoorOpens::Mimic { .. }),
        ];
        for (i, way) in ways.iter().enumerate() {
            assert!(share(placed.iter().filter(|d| way(&d.2)).count()), "way {i} has too many doors");
        }
        let looks: std::collections::BTreeSet<_> = placed.iter().map(|d| d.2.look).collect();
        for look in looks {
            assert!(share(placed.iter().filter(|d| d.2.look == look).count()), "{look:?} has too many doors");
        }

        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Doors", vec![]);
        crate::dungeon::delves::DelveRules::from_warrens(&warrens).install(&mut h).unwrap();
        let who = h.join("Ada", [0.; 3], 0.);
        for (i, f, spec) in &doors {
            let beside = |out: f32| {
                let [s, c] = solvane_base::flat::toward(f.yaw_deg);
                [f.at[0] + s * out, f.at[1], f.at[2] + c * out]
            };
            // (Nobody works a false wall they have not noticed.)
            if spec.look == DoorLook::Wall {
                let mark = solvane_areas::dungeon::Secret::mark(&f.id);
                h.players.get_mut(&who).unwrap().kit.discovered.insert(mark);
            }
            let mut knock = |out: f32| {
                h.put_player(who, beside(out), f.yaw_deg);
                h.take_events();
                h.apply_intent(who, Intent::Interact(f.id.clone()));
                h.mechanism_open(&f.id)
            };
            match &spec.opens {
                DoorOpens::Hand { from, .. } | DoorOpens::Mimic { from } => {
                    // Barred, it opens at once from where the bar lies.
                    let barred = spec.bar.as_ref().filter(|b| b.down).map(|b| b.side);
                    let side = from.or(barred);
                    let good = if side == Some(DoorSide::Behind) { -1.4 } else { 1.4 };
                    if let Some(winch) = &spec.handle {
                        let [s, c] = solvane_base::flat::toward(f.yaw_deg);
                        let over = (winch.at[0] - f.at[0]) * s + (winch.at[2] - f.at[2]) * c;
                        assert!(!knock(-1.4 * over.signum()), "{} opens from the side without its winch", f.id);
                        let [s, c] = solvane_base::flat::toward(winch.yaw);
                        h.put_player(who, [winch.at[0] + s, winch.at[1], winch.at[2] + c], winch.yaw);
                        h.apply_intent(who, Intent::Interact(f.id.clone()));
                        assert!(h.mechanism_open(&f.id), "the winch of {} does nothing", f.id);
                        continue;
                    }
                    assert!(side.is_none() || !knock(-good), "{} opens from the wrong side", f.id);
                    if spec.bar.as_ref().is_some_and(|b| !b.lay.is_empty()) {
                        assert!(!knock(good), "{}: the first hand lays its board", f.id);
                    }
                    for n in 1..=spec.blows() {
                        assert_eq!(knock(good), n == spec.blows(), "{} at blow {n}", f.id);
                    }
                }
                DoorOpens::Key { source, .. } => {
                    // From where the bar is laid a lock turns without a key.
                    let within = spec.bar.as_ref().map(|b| if b.side == DoorSide::Behind { -1.4 } else { 1.4 });
                    for out in [1.4, -1.4].into_iter().filter(|o| Some(*o) != within) {
                        assert!(!knock(out), "{} was never locked", f.id);
                    }
                    if let Some(out) = within {
                        assert!(knock(out), "{} shuts somebody in", f.id);
                        assert!(!spec.carried_by.is_empty() || warrens[*i].fittings.drops.iter().any(|(_, key, _)| key == source), "nobody has {source}");
                        continue;
                    }
                    let lever = warrens[*i].fixtures().find(|x| &x.id == source);
                    if let Some(lever) = lever {
                        h.put_player(who, [lever.at[0], lever.at[1], lever.at[2] + 1.], 0.);
                        h.apply_intent(who, Intent::Interact(source.clone()));
                        if !h.mechanism_open(&f.id) {
                            // Not a lever but a key, which has to be carried to its door.
                            h.put_player(who, beside(1.4), f.yaw_deg);
                            h.apply_intent(who, Intent::Interact(f.id.clone()));
                        }
                        assert!(h.mechanism_open(&f.id), "{source} does not open {}", f.id);
                    } else {
                        let dropped = warrens[*i].fittings.drops.iter().any(|(_, key, _)| key == source);
                        assert!(dropped || !spec.carried_by.is_empty(), "nobody drops {source}");
                    }
                }
                DoorOpens::Boss => {
                    assert!(!knock(1.4) && !knock(-1.4), "{} was never locked", f.id);
                    assert!(warrens[*i].fittings.drops.iter().any(|(_, door, _)| door == &f.id), "nobody lets go of {}", f.id);
                }
            }
        }
    }

    /// Arnd, 2026-12-30: a lever here that opens a door there is something nobody would build
    /// outside a game. The last one from before went on 2026-12-31. Never add one.
    const FAR_LEVERS: [&str; 0] = [];

    #[test]
    fn no_lever_is_out_of_sight_of_its_door() {
        const IN_SIGHT_M: f64 = 12.;
        let mut far = vec![];
        for entry in std::fs::read_dir(solvane_base::repo::data().join("dungeons")).unwrap() {
            let d: serde_json::Value = serde_json::from_slice(&std::fs::read(entry.unwrap().path()).unwrap()).unwrap();
            let fittings = || d["fittings"].as_array().into_iter().flatten();
            let at = |f: &serde_json::Value| [0, 1, 2].map(|i| f["at"][i].as_f64().unwrap());
            for door in fittings().filter(|f| f["kind"] == "door" && f.get("key").is_some()) {
                let Some(lever) = fittings().find(|f| f["id"] == door["key"] && f.get("lever").is_some()) else { continue };
                let (a, b) = (at(door), at(lever));
                if (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt() > IN_SIGHT_M {
                    far.push(door["id"].as_str().unwrap().to_owned());
                }
            }
        }
        far.sort();
        assert_eq!(far, FAR_LEVERS, "a lever stands beside its door; see docs/dungeons/doors.md");
    }

    #[test]
    fn whoever_waits_behind_a_door_or_poses_as_one_is_there() {
        let file = solvane_base::files::read_folder::<serde_json::Value>(&solvane_base::repo::data().join("encounters")).unwrap();
        for entry in std::fs::read_dir(solvane_base::repo::data().join("dungeons")).unwrap() {
            let d: serde_json::Value = serde_json::from_slice(&std::fs::read(entry.unwrap().path()).unwrap()).unwrap();
            let site = d["id"].as_str().unwrap_or_default();
            let camps = || file[site]["camps"].as_array().unwrap().iter();
            let crews = || file[site]["crews"].as_array().into_iter().flatten();
            let doors: Vec<_> = d["fittings"].as_array().into_iter().flatten().filter(|f| f["kind"] == "door").collect();
            for door in &doors {
                if let Some(camp) = door.get("rouses") {
                    assert!(camps().chain(crews()).any(|c| &c["id"] == camp), "{site}: nobody called {camp} waits behind {}", door["id"]);
                }
                for camp in door["used_by"].as_array().into_iter().flatten() {
                    // Of a crew of neighbours one house, `<crew>_<pair>`, has a door of its own.
                    let house = |c: &serde_json::Value| {
                        let mut pairs = c["pairs"].as_array().into_iter().flatten();
                        pairs.any(|p| *camp == format!("{}_{}", c["id"].as_str().unwrap(), p["id"].as_str().unwrap()))
                    };
                    let there = camps().chain(crews()).any(|c| &c["id"] == camp) || crews().any(house);
                    assert!(there, "{site}: nobody called {camp} uses {}", door["id"]);
                }
                for by in door["carried_by"].as_array().into_iter().flatten() {
                    let slot = by["mob"].as_u64().unwrap_or(0) as usize;
                    let has = |mobs: &serde_json::Value| mobs.as_array().is_some_and(|m| slot < m.len());
                    // A crew's people are the camps `<crew>` (at home) and `<crew>_<pair>`.
                    let of_crew = |c: &serde_json::Value| {
                        let (id, camp) = (c["id"].as_str().unwrap(), by["camp"].as_str().unwrap());
                        let pairs = c["pairs"].as_array().into_iter().flatten();
                        camp == id && has(&c["home"]["mobs"])
                            || pairs.into_iter().any(|p| camp == format!("{id}_{}", p["id"].as_str().unwrap()) && has(&p["mobs"]))
                    };
                    let there = camps().any(|c| c["id"] == by["camp"] && has(&c["mobs"])) || crews().any(of_crew);
                    assert!(there, "{site}: nobody is there to carry the key of {}: {by}", door["id"]);
                }
                let posing = camps().filter(|c| c["poses_as"] == door["id"]).count();
                assert_eq!(posing, usize::from(door["opens"] == "mimic"), "{site}: {posing} mimics pose as {}", door["id"]);
            }
            for c in camps().filter(|c| c.get("poses_as").is_some()) {
                assert!(doors.iter().any(|d| d["id"] == c["poses_as"]), "{site}: {} poses as no door", c["id"]);
            }
        }
    }
}
