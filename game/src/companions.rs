//! Solo recruits occupy real town posts. In the party they use ordinary guest
//! seats, combat, XP sharing and movement. A recruit's save belongs to one hero.
use super::*;
use solvane_game::townsfolk::Giver;
use solvane_rules::save::{Body as Build, SaveError};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Recruit {
    name: String,
    class: String,
    people: String,
    body: Build,
    height_m: f32,
    hair: String,
    #[serde(default)]
    beard: String,
    level: u32,
    trainer: String,
    outpost: Option<String>,
}

struct Candidate {
    post: String,
    spawn: CharacterSave,
    save: CharacterSave,
    dir: SaveDir,
    started: Option<f64>,
    dirty: bool,
}

impl Candidate {
    fn present(&self, played: f64) -> bool {
        self.started.is_none() && self.save.return_at.is_none_or(|t| played >= t)
    }

    fn fall(&mut self, played: f64, delay: u32) {
        self.save = self.spawn.clone();
        self.save.return_at = Some(played + f64::from(delay));
        self.started = None;
        self.dirty = true;
    }
}

#[derive(Default)]
pub(super) struct Roster {
    people: Vec<Candidate>,
    meeting: Option<usize>,
    /// Reserved until the in-memory relay seats the guest.
    pending: Option<(usize, [f32; 3], f32)>,
    pub open: bool,
}

/// Dirty files stay dirty until the writer confirms this exact snapshot.
#[derive(Default)]
pub(super) struct PartyFiles(Vec<(usize, SaveDir, CharacterSave)>);

impl PartyFiles {
    pub fn write(&self) -> Result<(), SaveError> {
        let mut result = Ok(());
        for (_, dir, save) in &self.0 {
            if let Err(e) = dir.save_character(save) {
                result = Err(SaveError(format!("{}: {}", save.name, e.0)));
            }
        }
        result
    }
}

impl Roster {
    pub fn load(
        rules: &'static Rules,
        saves: &SaveDir,
        hero: &CharacterSave,
        book: &QuestBook,
        folk: &mut Folk,
        world: &std::path::Path,
        temporary_bram: bool,
    ) -> EngineResult<Self> {
        // Old menu copies were made at the hero's level. Keep those files
        // untouched and give fixed-level world recruits their own namespace.
        let root = saves
            .root
            .join("companions")
            .join(hero.file_stem())
            .join("world");
        let records: Vec<Recruit> =
            solvane_base::files::read_json(&world.join("companions.json")).map_err(bad)?;
        let mut roster = Self::default();
        for r in records {
            if temporary_bram && r.name == "Bram" {
                continue;
            }
            let mentor = book
                .person(&r.trainer)
                .ok_or_else(|| bad(format!("Unknown trainer {}", r.trainer)))?;
            let hall = rules
                .hall_of(&r.class)
                .ok_or_else(|| bad(format!("No hall for {}", r.class)))?
                .0;
            if mentor.serves.as_deref() != Some("trainer")
                || mentor.hall.as_deref() != Some(hall)
                || !(1..rules.progression.level_cap).contains(&r.level)
            {
                return Err(bad(format!("Invalid trainer or level for {}", r.name)));
            }
            let mut spawn = demo_character(rules, &r.name, &r.people, &r.class, r.level)?;
            let post = format!("recruit_{}", spawn.file_stem());
            if roster.people.iter().any(|c| c.post == post) {
                return Err(bad(format!("Duplicate recruit {}", r.name)));
            }
            // A hero can share a given name with an authored adventurer.
            if spawn.file_stem() == hero.file_stem() {
                spawn.name.push('a');
            }
            spawn.look.body = r.body;
            spawn.look.face_seed = post
                .bytes()
                .fold(0u64, |v, b| v.wrapping_mul(131) + b as u64);
            let [low, high] = rules.character.races[&r.people].height_m;
            if !(low..=high).contains(&r.height_m) {
                return Err(bad(format!("Invalid height for {}", r.name)));
            }
            spawn.look.height_m = r.height_m;
            spawn.look.hair = r.hair;
            spawn.look.beard = r.beard;
            spawn.look.hair_colour = Some(folk.spec().givers[&r.trainer].hair);
            let dir = SaveDir::new(&root, rules);
            let mut save = spawn.clone();
            if dir.taken(&spawn.name) {
                match dir.load_character(&spawn.file_stem(), version()) {
                    Ok(c)
                        if c.name == spawn.name
                            && c.class == spawn.class
                            && c.people == spawn.people
                            && c.level >= spawn.level
                            && !c.gm =>
                    {
                        save = c
                    }
                    _ => {
                        solvane_game::glog!(
                            "solvane: cannot read companion save for {}",
                            spawn.name
                        );
                        continue;
                    }
                }
            }
            let mut person = mentor.clone();
            person.id = post.clone();
            person.name = format!("{}  ·  {}", save.name, save.class);
            if let Some(town) = r.outpost {
                person.town = town;
                person.post = "market".into();
            }
            person.body = r.body.id().into();
            person.people = r.people;
            person.serves = None;
            person.hall = None;
            folk.add_recruit(person, save.look.clone(), &r.trainer)
                .map_err(bad)?;
            roster.people.push(Candidate {
                post,
                spawn,
                save,
                dir,
                started: None,
                dirty: false,
            });
        }
        Ok(roster)
    }

    /// Continuing a party is not a new hire. A level gained together never
    /// makes a companion abandon the hero on reload.
    pub fn resume(&mut self, hero: &CharacterSave, limit: u32) -> Vec<CharacterSave> {
        let mut group = vec![];
        for p in &mut self.people {
            if hero.travelling.contains(&p.post)
                && p.save.return_at.is_none()
                && group.len() + 1 < limit as usize
            {
                p.started = Some(hero.played_s);
                group.push(p.save.clone());
            }
        }
        group
    }

    pub fn record(&self, hero: &mut CharacterSave) {
        hero.travelling = self
            .people
            .iter()
            .filter(|p| p.started.is_some())
            .map(|p| p.post.clone())
            .collect();
    }

    pub fn sync(&self, folk: &mut Folk, played: f64, local: bool) {
        for p in &self.people {
            folk.recruit_present(&p.post, local && p.present(played));
        }
    }

    pub fn at(&self, post: &str) -> Option<usize> {
        self.people.iter().position(|p| p.post == post)
    }

    /// The recruit dialog for the candidate met in town.
    pub fn show(&mut self, meeting: usize) {
        self.meeting = Some(meeting);
        self.open = true;
    }

    /// Fallen companions on their way home: who, and seconds until back.
    pub fn away(&self, played: f64) -> Vec<(&CharacterSave, f64)> {
        let mut away: Vec<_> = (self.people.iter())
            .filter(|p| p.started.is_none())
            .filter_map(|p| {
                p.save
                    .return_at
                    .filter(|&t| t > played)
                    .map(|t| (&p.save, t - played))
            })
            .collect();
        away.sort_by(|a, b| a.1.total_cmp(&b.1));
        away
    }

    /// What happens if `name` falls, in two short lines (orders panel).
    pub fn falls(&self, name: &str, delay: u32) -> Option<[String; 2]> {
        let p = self
            .people
            .iter()
            .find(|p| p.save.name == name && p.started.is_some())?;
        Some([
            format!(
                "If they fall, they go home and return at level {}",
                p.spawn.level
            ),
            format!(
                "after {} min of play, without earned XP or gear.",
                delay / 60
            ),
        ])
    }

    /// One companion leaves the party (after `save`); the rest stay.
    pub fn part_one(&mut self, name: &str) {
        if let Some(p) = self.people.iter_mut().find(|p| p.save.name == name) {
            p.started = None;
        }
        if self
            .pending
            .is_some_and(|(i, ..)| self.people[i].save.name == name)
        {
            self.pending = None;
        }
    }

    pub fn hint(&self, index: usize) -> String {
        let c = &self.people[index].save;
        format!("Talk to {}  ·  Level {} {}", c.name, c.level, c.class)
    }

    pub fn pending_at(&self) -> Option<([f32; 3], f32)> {
        self.pending.map(|(_, at, yaw)| (at, yaw))
    }

    pub fn joined(&mut self, host: &mut Host, id: PlayerId, name: &str) {
        if let Some(index) = self
            .people
            .iter()
            .position(|p| p.started.is_some() && p.save.name == name)
        {
            host.mark_companion(id);
            if self.pending.is_some_and(|(i, ..)| i == index) {
                self.pending = None;
            }
        }
    }

    pub fn cancel_pending(&mut self) {
        if let Some((i, ..)) = self.pending.take() {
            self.people[i].started = None;
        }
    }

    pub fn fallen(&mut self, name: &str, played: f64, delay: u32) {
        if let Some(p) = self
            .people
            .iter_mut()
            .find(|p| p.save.name == name && p.started.is_some())
        {
            p.fall(played, delay);
        }
    }

    fn check(
        &self,
        host: &Host,
        posts: &[Giver],
        played: f64,
    ) -> Result<(usize, [f32; 3], f32), String> {
        let i = self.meeting.ok_or("Meet a companion in person")?;
        let p = &self.people[i];
        let hero = host.player(PlayerId(0)).ok_or("Hero unavailable")?;
        if host.is_mirror() {
            return Err("Only the host can recruit".into());
        }
        if hero.dead_since.is_some() {
            return Err("You must be alive".into());
        }
        if !host.party_calm() {
            return Err("Finish your fight first".into());
        }
        if self.pending.is_some() || !p.present(played) {
            return Err("Unavailable".into());
        }
        let g = posts
            .iter()
            .find(|g| {
                g.id == p.post
                    && g.entity.is_some()
                    && solvane_game::host::interaction_distance(hero.feet, g.feet.to_array())
                        <= solvane_game::host::TALK_M
            })
            .ok_or("Move closer to talk")?;
        let party = &host.rules().session.party;
        let required = p.save.level.saturating_add(party.companion_level_gap);
        if hero.kit.level < required {
            return Err(format!("Reach level {required} to recruit"));
        }
        if host.players().count() >= party.max_players as usize {
            return Err("Party full".into());
        }
        Ok((i, g.feet.to_array(), g.yaw_deg))
    }

    pub fn recruit(
        &mut self,
        host: &Host,
        posts: &[Giver],
        played: f64,
    ) -> Result<CharacterSave, String> {
        let meeting = self.check(host, posts, played)?;
        let candidate = &mut self.people[meeting.0];
        candidate.started = Some(played);
        candidate.save.return_at = None;
        self.pending = Some(meeting);
        self.open = false;
        Ok(candidate.save.clone())
    }

    pub fn part(&mut self) {
        self.pending = None;
        for p in &mut self.people {
            p.started = None;
        }
        self.open = false;
    }

    pub fn save(&mut self, host: &Host, map: &str, played: f64) -> Result<(), SaveError> {
        let files = self.snapshot(host, map, played);
        files.write()?;
        self.acknowledge(&files);
        Ok(())
    }

    pub fn acknowledge(&mut self, files: &PartyFiles) {
        for (index, _, saved) in &files.0 {
            let p = &mut self.people[*index];
            // A companion may have fallen since the snapshot. Never clear
            // that new respawn timer when the previous write completes.
            if p.save == *saved {
                p.dirty = false;
            }
        }
    }

    pub fn snapshot(&mut self, host: &Host, map: &str, played: f64) -> PartyFiles {
        let mut files = PartyFiles::default();
        for (index, p) in self.people.iter_mut().enumerate() {
            if let Some(started) = p.started {
                let Some((id, _)) = host
                    .players()
                    .find(|(id, a)| id.0 != 0 && a.name == p.save.name)
                else {
                    continue;
                };
                let total = p.save.played_s + (played - started).max(0.);
                if let Some(mut new) =
                    host.character_save(id, &p.save, front::WORLD, map, total, now_s(), version())
                {
                    new.place = None;
                    new.bind = None;
                    p.save = new;
                    p.started = Some(played);
                    p.dirty = true;
                }
            }
            if p.dirty {
                files.0.push((index, p.dir.clone(), p.save.clone()));
            }
        }
        files
    }

    pub fn draw(
        &mut self,
        frame: &Frame,
        skin: &UiSkin,
        now: f32,
        host: &Host,
        posts: &[Giver],
        played: f64,
    ) -> Option<MenuPick> {
        use engine::egui::{pos2, vec2, Align2, Rect};
        let ui = frame.ui.skin(skin, now).design_height(900.);
        let size = ui.size();
        let panel = Rect::from_center_size(pos2(size.x / 2., size.y / 2.), vec2(526., 490.));
        let closed = ui
            .window(
                engine::ui_skin::Window::titled("local_roster", panel, "Travelling companions")
                    .modal(),
            )
            .closed;
        let at = |dy| pos2(panel.center().x, panel.min.y + dy);
        let row = |dy| Rect::from_center_size(at(dy), vec2(380., 46.));
        let caption = |dy, text: &str| ui.label(at(dy), Align2::CENTER_CENTER, text, "caption");
        if closed
            || ui
                .button("roster_back", row(438.), "Back", ButtonKind::Normal, true)
                .clicked
        {
            self.open = false;
            return None;
        }
        if let Some(i) = self.meeting {
            let p = &self.people[i];
            ui.label(at(88.), Align2::CENTER_CENTER, &p.save.name, "title");
            caption(
                125.,
                &format!(
                    "Level {}  ·  {}  ·  {}",
                    p.save.level, p.save.people, p.save.class
                ),
            );
            let party_rules = &host.rules().session.party;
            let check = self.check(host, posts, played);
            if ui
                .button(
                    "roster_invite",
                    row(185.),
                    check
                        .as_ref()
                        .err()
                        .map(String::as_str)
                        .unwrap_or("Recruit"),
                    ButtonKind::Primary,
                    check.is_ok(),
                )
                .clicked
            {
                return Some(MenuPick::Recruit);
            }
            caption(242., "Nearby kills share XP. We can level together.");
            caption(
                274.,
                "The ... on my party frame gives orders. Parting keeps my progress.",
            );
            caption(
                306.,
                &format!(
                    "If I fall, I return here at level {} after {} min of play.",
                    p.spawn.level,
                    party_rules.companion_return_s / 60
                ),
            );
            caption(
                338.,
                "I lose my earned XP and return with my starting gear.",
            );
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_rules as rules;
    use solvane_base::flat;
    use solvane_game::host::{OpenGround, XpFrom};

    fn load(saves: &SaveDir, hero: &CharacterSave) -> Roster {
        let world = root().join("../data/world/veridia");
        let book = Arc::new(QuestBook::load(world.join("quests.json"), rules()).unwrap());
        let mut folk = Folk::new(&root(), FolkSpec::load(&root()).unwrap(), book.clone()).unwrap();
        Roster::load(rules(), saves, hero, &book, &mut folk, &world, false).unwrap()
    }

    fn post(id: &str) -> Giver {
        Giver {
            id: id.into(),
            name: "Bram".into(),
            entity: Some(EntityId::from_raw(1)),
            feet: Vec3::ZERO,
            yaw_deg: 32.,
            town: "valenport".into(),
        }
    }

    #[test]
    fn every_class_has_a_trainer_recruit_and_hubs_are_small() {
        let world = root().join("../data/world/veridia");
        let records: Vec<Recruit> =
            solvane_base::files::read_json(&world.join("companions.json")).unwrap();
        let book = QuestBook::load(world.join("quests.json"), rules()).unwrap();
        let mut hubs = BTreeMap::<_, BTreeSet<_>>::new();
        let mut classes = BTreeSet::new();
        let mut local = BTreeSet::new();
        for r in &records {
            if r.outpost.is_some() {
                continue;
            }
            let mentor = book.person(&r.trainer).unwrap();
            assert_eq!(
                mentor.hall.as_deref(),
                Some(rules().hall_of(&r.class).unwrap().0)
            );
            classes.insert(&r.class);
            assert!(local.insert((&mentor.town, &r.class)));
            assert!(hubs.entry(&mentor.town).or_default().insert(r.level));
        }
        assert_eq!(classes, rules().classes.keys().collect());
        let trainer_towns: BTreeSet<_> = book
            .all_people()
            .filter(|p| p.serves.as_deref() == Some("trainer"))
            .map(|p| &p.town)
            .collect();
        assert_eq!(hubs.keys().copied().collect::<BTreeSet<_>>(), trainer_towns);
        assert!(hubs
            .values()
            .all(|levels| levels.contains(&1) && levels.len() <= 3));
    }

    #[test]
    #[ignore = "slow: validates companion posts on the real continent"]
    fn recruit_posts_fit_the_real_towns_and_leave_room_for_guards() {
        let r = rules();
        let data = root().join("../data");
        let world = data.join("world/veridia");
        let hero = demo_character(r, "Dawn", "elf", "magician", 2).unwrap();
        let saves = SaveDir::new(
            std::env::temp_dir().join(format!("solvane-posts-{}", std::process::id())),
            r,
        );
        let book = Arc::new(QuestBook::load(world.join("quests.json"), r).unwrap());
        let mut folk = Folk::new(&root(), FolkSpec::load(&root()).unwrap(), book.clone()).unwrap();
        let roster = Roster::load(r, &saves, &hero, &book, &mut folk, &world, false).unwrap();
        let land = Arc::new(land::game_continent(&data, land::game_area().unwrap(), 8.).unwrap());
        let towns = solvane_game::towns::MapTowns::new(land.clone());
        let mut seen = BTreeSet::new();
        for place in &land.map.places {
            let Some(plan) = towns.plan_of(&place.id) else {
                continue;
            };
            let posts = folk.posts(&plan.plan, &place.id, &land.map).unwrap();
            let taken = posts
                .iter()
                .map(|(_, p)| [p.spot[0], p.spot[1]])
                .collect::<Vec<_>>();
            if let Some(watch) = folk.spec().watch.get(&place.id) {
                solvane_game::townsfolk::watch_places(&plan.plan, &place.id, watch, &taken)
                    .unwrap();
            }
            for (p, at) in &posts {
                let Some(i) = roster.at(&p.id) else { continue };
                assert!(seen.insert(i));
                let candidate = &roster.people[i];
                let distance =
                    |spot: [f64; 3]| flat::dist([at.spot[0], at.spot[1]], [spot[0], spot[1]]);
                if candidate.spawn.level <= 4 {
                    let hall = r.hall_of(&candidate.spawn.class).unwrap().0;
                    let (_, trainer) = posts
                        .iter()
                        .find(|(t, _)| t.hall.as_deref() == Some(hall))
                        .unwrap();
                    let gap = distance(trainer.spot);
                    println!("{} in {}: {gap:.1} m from trainer", p.name, place.id);
                    assert!((1.5..=5.0).contains(&gap));
                }
            }
        }
        assert_eq!(seen.len(), roster.people.len());
    }

    #[test]
    #[ignore = "slow: rotates real hero and companion saves"]
    fn roster_round_trip_keeps_originals_and_cancels_exit_on_error() {
        let r = rules();
        let folder =
            std::env::temp_dir().join(format!("solvane-roster-{}-{}", std::process::id(), now_s()));
        std::fs::create_dir(&folder).unwrap();
        let saves = SaveDir::new(&folder, r);
        let mut hero = demo_character(r, "Dawn", "elf", "magician", 2).unwrap();
        let original = demo_character(r, "Bram", "human", "warrior", 14).unwrap();
        let path = saves.save_character(&original).unwrap();
        let before = std::fs::read(&path).unwrap();
        let mut roster = load(&saves, &hero);
        let mut host = Host::new(r, OpenGround, "Downs", vec![]);
        host.join_saved(&hero, [0.; 3], 0.).unwrap();
        let i = roster.at("recruit_bram").unwrap();
        roster.show(i);
        let c = roster.recruit(&host, &[post("recruit_bram")], 10.).unwrap();
        assert_eq!(c.level, 1);
        let guest = host.join_saved(&c, [0.; 3], 0.).unwrap();
        roster.joined(&mut host, guest, &c.name);
        host.grant_xp(
            guest,
            r.xp_to_next(1) + 2.,
            XpFrom::Discovery {
                site: "town".into(),
            },
        );
        let blocked = roster.people[i].dir.root.clone();
        std::fs::create_dir_all(blocked.parent().unwrap()).unwrap();
        std::fs::write(&blocked, b"broken").unwrap();
        let mut leave = Some(true);
        let mut job = checkpoint::Snapshot {
            hero: hero.clone(),
            world: None,
            chest: None,
            party: roster.snapshot(&host, "map", 15.),
        };
        assert!(job.finish_save(&saves, &mut roster, &mut leave).is_err());
        assert_eq!(leave, None);
        std::fs::remove_file(blocked).unwrap();
        hero.played_s = 25.;
        roster.record(&mut hero);
        let mut writer = checkpoint::Writer::new(saves.clone()).unwrap();
        job.hero = hero.clone();
        job.party = roster.snapshot(&host, "map", 25.);
        writer.submit(job).unwrap();
        assert!(writer.pending());
        writer.complete(&mut roster, true).unwrap().unwrap();
        assert!(!writer.pending());
        let hero = saves.load_character(&hero.file_stem(), version()).unwrap();
        let mut restored = load(&saves, &hero);
        let party = restored.resume(&hero, 4);
        assert_eq!(party.len(), 1);
        assert_eq!(
            (party[0].level, party[0].xp, party[0].played_s),
            (2, 2, 15.)
        );
        restored.part();
        assert!(restored.people[i].present(25.));
        assert_eq!(restored.people[i].save.level, 2);
        let older = roster.snapshot(&host, "map", 25.);
        roster.fallen("Bram", 25., r.session.party.companion_return_s);
        roster.acknowledge(&older);
        assert!(roster.people[i].dirty);
        roster.save(&host, "map", 26.).unwrap();
        let mut restored = load(&saves, &hero);
        assert!(restored.resume(&hero, 4).is_empty());
        assert!(!restored.people[i].present(924.));
        assert!(restored.people[i].present(925.));
        assert_eq!(restored.people[i].save.level, 1);
        assert_eq!(before, std::fs::read(path).unwrap());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn recruitment_checks_physical_post_and_level_only_at_join() {
        let r = rules();
        let hero = demo_character(r, "Dawn", "elf", "magician", 1).unwrap();
        let saves = SaveDir::new(
            std::env::temp_dir().join(format!("solvane-meet-{}", std::process::id())),
            r,
        );
        let mut roster = load(&saves, &hero);
        let i = roster.at("recruit_bram").unwrap();
        let mut host = Host::new(r, OpenGround, "Downs", vec![]);
        let me = host.join_saved(&hero, [0.; 3], 0.).unwrap();
        let mut posts = [post("recruit_bram")];
        roster.show(i);
        assert!(roster.recruit(&host, &posts, 0.).is_err());
        host.grant_xp(
            me,
            r.xp_to_next(1),
            XpFrom::Discovery {
                site: "town".into(),
            },
        );
        posts[0].feet.y = 10.;
        assert!(roster.recruit(&host, &posts, 0.).is_err());
        posts[0].feet.y = 0.;
        let c = roster.recruit(&host, &posts, 1.).unwrap();
        assert_eq!(roster.pending_at(), Some(([0.; 3], 32.)));
        assert!(roster.recruit(&host, &posts, 1.).is_err());
        let guest = host.join_saved(&c, [0.; 3], 0.).unwrap();
        roster.joined(&mut host, guest, &c.name);
        host.grant_xp(
            guest,
            r.xp_to_next(1),
            XpFrom::Discovery {
                site: "town".into(),
            },
        );
        assert_eq!(
            host.player(guest).unwrap().kit.level,
            host.player(me).unwrap().kit.level
        );
        host.apply_intent(guest, Intent::Cheat(Cheat::Die));
        assert!(host.player(guest).is_none());
        let [(id, name)] = host.take_fallen_companions().try_into().unwrap();
        assert_eq!(guest, id);
        roster.fallen(&name, 14., r.session.party.companion_return_s);
        assert!(!roster.people[i].present(913.99));
        assert!(roster.people[i].present(914.));
        assert_eq!(roster.people[i].save.level, 1);
        assert_eq!(roster.people[i].save.xp, 0);
    }
}

#[cfg(test)]
mod cinderwick;
