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
            solvane_game::data_file::read_json(&world.join("companions.json")).map_err(bad)?;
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
            spawn.look.hair_colour = folk.spec().givers[&r.trainer].hair.clone();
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

    pub fn show(&mut self, meeting: Option<usize>) {
        self.meeting = meeting;
        self.open = true;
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
        limit: u32,
    ) -> Result<(usize, [f32; 3], f32), String> {
        let i = self.meeting.ok_or("Meet a companion in person")?;
        let p = &self.people[i];
        let hero = host.player(PlayerId(0)).ok_or("Hero unavailable")?;
        if host.is_mirror() || hero.dead_since.is_some() || !host.calm() {
            return Err("You must be alive and out of combat".into());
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
        if hero.kit.level <= p.save.level {
            return Err(format!("Reach level {} to recruit", p.save.level + 1));
        }
        if host.players().count() >= limit as usize {
            return Err("Party full".into());
        }
        Ok((i, g.feet.to_array(), g.yaw_deg))
    }

    pub fn recruit(
        &mut self,
        host: &Host,
        posts: &[Giver],
        played: f64,
        limit: u32,
    ) -> Result<CharacterSave, String> {
        let meeting = self.check(host, posts, played, limit)?;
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

    pub fn finish_save(
        &mut self,
        primary: Result<(), SaveError>,
        host: &Host,
        map: &str,
        played: f64,
        leave: &mut Option<bool>,
    ) -> Result<(), SaveError> {
        let saved = primary.and(self.save(host, map, played));
        if saved.is_err() {
            *leave = None;
        }
        saved
    }

    pub fn save(&mut self, host: &Host, map: &str, played: f64) -> Result<(), SaveError> {
        let mut result = Ok(());
        for p in &mut self.people {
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
                match p.dir.save_character(&p.save) {
                    Ok(_) => p.dirty = false,
                    Err(e) => result = Err(SaveError(format!("{}: {}", p.save.name, e.0))),
                }
            }
        }
        result
    }

    pub fn draw(
        &mut self,
        frame: &Frame,
        skin: &UiSkin,
        now: f32,
        party: bool,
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
            let check = self.check(host, posts, played, party_rules.max_players);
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
            caption(274., "Part ways and I'll keep my progress.");
            caption(
                306.,
                &format!(
                    "If I fall, I return here at level {} after {} min of play.",
                    p.spawn.level,
                    party_rules.companion_return_s / 60
                ),
            );
            caption(338., "I lose my earned XP and return with my starting gear.");
        } else {
            caption(78., "Look near class trainers for travelling companions.");
            caption(106., "Talk to one below your level to recruit them.");
            caption(134., "Experienced adventurers can be found farther afield.");
            let mut y = 182.;
            for p in self.people.iter().filter(|p| p.started.is_some()) {
                let level = host
                    .players()
                    .find(|(_, a)| a.name == p.save.name)
                    .map_or(p.save.level, |(_, a)| a.kit.level);
                caption(
                    y,
                    &format!("{}  ·  Level {} {}", p.save.name, level, p.save.class),
                );
                y += 28.;
            }
            let mut fallen = self
                .people
                .iter()
                .filter_map(|p| {
                    p.save
                        .return_at
                        .filter(|&t| t > played)
                        .map(|t| (t - played, p))
                })
                .collect::<Vec<_>>();
            fallen.sort_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((left, p)) = fallen.first() {
                let seconds = left.ceil() as u32;
                caption(
                    278.,
                    &format!(
                        "Next return  ·  {} in {}m {:02}s",
                        p.save.name,
                        seconds / 60,
                        seconds % 60
                    ),
                );
            }
            caption(
                310.,
                "Enter opens party chat. Try “wait here” or “follow me”.",
            );
        }
        if party
            && ui
                .button(
                    "roster_part",
                    row(375.),
                    "Save and part ways",
                    ButtonKind::Normal,
                    host.calm() && self.pending.is_none(),
                )
                .clicked
        {
            return Some(MenuPick::Part);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_game::host::{OpenGround, XpFrom};
    use std::sync::OnceLock;

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| Rules::load(root().join("../data")).unwrap())
    }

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
            solvane_game::data_file::read_json(&world.join("companions.json")).unwrap();
        let book = QuestBook::load(world.join("quests.json"), rules()).unwrap();
        let mut hubs = BTreeMap::<_, BTreeSet<_>>::new();
        let mut classes = BTreeSet::new();
        for r in &records {
            if r.outpost.is_some() {
                continue;
            }
            let mentor = book.person(&r.trainer).unwrap();
            assert_eq!(
                mentor.hall.as_deref(),
                Some(rules().hall_of(&r.class).unwrap().0)
            );
            assert!(classes.insert(&r.class));
            assert!(hubs.entry(&mentor.town).or_default().insert(r.level));
        }
        assert_eq!(classes, rules().classes.keys().collect());
        assert_eq!(hubs.len(), 5);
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
            let posts = folk.posts(&plan.plan, &place.id).unwrap();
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
                let distance = |spot: [f64; 3]| (at.spot[0] - spot[0]).hypot(at.spot[1] - spot[1]);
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
        roster.show(Some(i));
        let c = roster
            .recruit(&host, &[post("recruit_bram")], 10., 4)
            .unwrap();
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
        assert!(roster
            .finish_save(Ok(()), &host, "map", 15., &mut leave)
            .is_err());
        assert_eq!(leave, None);
        std::fs::remove_file(blocked).unwrap();
        hero.played_s = 25.;
        roster.record(&mut hero);
        roster
            .finish_save(
                saves.save_character(&hero).map(|_| ()),
                &host,
                "map",
                25.,
                &mut leave,
            )
            .unwrap();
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
        roster.fallen("Bram", 25., r.session.party.companion_return_s);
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
        roster.show(Some(i));
        assert!(roster.recruit(&host, &posts, 0., 4).is_err());
        host.grant_xp(
            me,
            r.xp_to_next(1),
            XpFrom::Discovery {
                site: "town".into(),
            },
        );
        posts[0].feet.y = 10.;
        assert!(roster.recruit(&host, &posts, 0., 4).is_err());
        posts[0].feet.y = 0.;
        let c = roster.recruit(&host, &posts, 1., 4).unwrap();
        assert_eq!(roster.pending_at(), Some(([0.; 3], 32.)));
        assert!(roster.recruit(&host, &posts, 1., 4).is_err());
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
