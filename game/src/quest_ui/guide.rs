//! Leads the player to where each quest goes on. What a straight arrow can
//! say, [`Compass`] says. A guide knows the rest: the ground where the hunted
//! live, the nearest way into the dungeon a quest goes on in, every bend
//! inside it, and the way out again.
//!
//! One quest is looked at anew each frame at most, and what takes long (the
//! net of a dungeon's walks) is made on a thread of its own.
use super::compass::{Compass, Found};
use super::grounds::{dungeon_at, Ground, Grounds, Hunter};
use super::*;
use engine::parallel::Job;
use solvane_areas::dungeon::{
    ways::{Lead as Walk, Ways},
    Warren,
};
use solvane_base::flat;
use solvane_rules::quests::{Destination, Lead, Prey};
use std::collections::BTreeMap;
use std::sync::Arc;

/// A quest's guide is looked at anew this often (s).
const ANEW_S: f32 = 0.25;
/// Whoever is this near the ground of a hunt sees for themselves (m).
const HUNT_M: f32 = 14.;
/// Whoever is this near a floor's height is on it (m).
const FLOOR_M: f32 = 4.;
/// This near a bend or a door there is nothing left to point to (m).
const THERE_M: f32 = 2.;

/// How the way goes on from here.
#[derive(Clone, Debug, PartialEq)]
pub enum Way {
    /// Straight over the land.
    Straight,
    /// On through the dungeon.
    Through,
    /// Into a dungeon by the entrance of this name.
    In(String),
    /// Out of the dungeon first.
    Out,
}

/// Where a quest goes on, as the arrow, the list and the maps show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Guide {
    /// Whom or what it leads to, if that has a name.
    pub name: Option<String>,
    /// Where to go now: the next bend, the door, or the place itself.
    pub spot: [f32; 3],
    /// What the map marks: the door while outside, else the place itself.
    pub mark: [f32; 3],
    /// How far it is on foot to there (m).
    pub left_m: f32,
    pub way: Way,
    /// Nearer than this the arrow goes.
    reach: f32,
}

/// Metres as one says them: "40 m", "1.2 km".
fn metres(m: f32) -> String {
    if m >= 1000. {
        return format!("{:.1} km", m / 1000.);
    }
    format!("{:.0} m", (m / 10.).round().max(1.) * 10.)
}

/// The entrance's name without the level the map writes behind it.
fn door_name(name: &str) -> &str {
    name.split(" · ").next().unwrap_or(name)
}

impl Guide {
    pub(super) fn bearing(&self, feet: [f32; 3], yaw: f32) -> Option<f32> {
        let left = flat::dist(self.spot, feet);
        let there = left <= self.reach && (self.way == Way::Straight || (self.spot[1] - feet[1]).abs() < 3.);
        (!there).then(|| crate::view::toward_deg(feet, yaw, self.spot)).flatten()
    }

    fn how(&self) -> String {
        let left = metres(self.left_m);
        match &self.way {
            Way::Straight => left,
            Way::Through => format!("{left} on foot"),
            Way::In(door) => format!("way in by {}, {left}", door_name(door)),
            Way::Out => format!("way out, {left}"),
        }
    }

    /// "Gillmother: 240 m on foot."
    pub fn line(&self) -> String {
        match &self.name {
            Some(name) => format!("{name}: {}.", self.how()),
            None => format!("{}.", solvane_base::words::capital(&self.how())),
        }
    }
}

/// The walks of a dungeon, made when somebody first needs them.
enum Net {
    Making(Job<Ways>),
    Made(Ways),
}

/// A way worked out before, and what it was worked out for.
struct Walked {
    dungeon: usize,
    to: [f32; 3],
    out: bool,
    /// How many doors stood open then: with another one open there may be a shorter way.
    doors: usize,
    walk: Walk,
}

/// What is known of one quest's way.
#[derive(Default)]
struct Kept {
    seen: f32,
    goal: Option<[f32; 3]>,
    aloft: Option<[f32; 3]>,
    walked: Option<Walked>,
    guide: Option<Guide>,
}

#[derive(Default)]
pub struct Guides {
    dungeons: Vec<Arc<Warren>>,
    nets: BTreeMap<usize, Net>,
    grounds: Grounds,
    rolled: Option<Job<Result<Grounds, String>>>,
    kept: BTreeMap<String, Kept>,
}

/// A quest, its next stop, and where whoever gave it lives.
type Stop<'a> = (&'a str, Destination<'a>, Option<[f32; 2]>);

/// What things are called.
struct Names<'a> {
    rules: &'a Rules,
    places: &'a BTreeMap<String, String>,
}

/// Where a quest goes on, before the way there is known.
struct Goal {
    at: [f32; 3],
    dungeon: Option<usize>,
    name: Option<String>,
    reach: f32,
    /// Over the land, too, the guide leads there and the maps mark it.
    marked: bool,
    /// See [`Ground::aloft`].
    aloft: bool,
}

impl Guides {
    /// `rolled` brings the grounds that take a while to work out.
    pub fn new(dungeons: Vec<Arc<Warren>>, grounds: Grounds, rolled: Option<Job<Result<Grounds, String>>>) -> Self {
        Self { dungeons, grounds, rolled, ..Default::default() }
    }

    /// For a test of the whole world: every ground there is, waited for.
    pub fn with_all_grounds(mut self) -> Result<Self, String> {
        if let Some(more) = self.rolled.take() {
            self.grounds.join(more.wait()??);
        }
        Ok(self)
    }

    /// The ground a hunt asked for at `home` is on, seen from there: whose, and where.
    pub fn ground(&self, rules: &Rules, prey: Prey<'_>, host: &Host, home: [f32; 2], near: Option<[f32; 2]>) -> Option<(String, [f32; 3])> {
        let hunter = Hunter { host, dungeons: &self.dungeons, feet: [home[0], 0., home[1]], inside: None, home: Some(home), near, kept: None };
        let kinds = Hunter::kinds(rules, prey);
        hunter.ground(&self.grounds, &kinds).map(|(kind, g)| (kind.to_owned(), g.at))
    }

    /// The very spot of a hunt on a floor high over the land, for what leads up there.
    pub(super) fn aloft(&self, quest: &str) -> Option<[f32; 3]> {
        self.kept.get(quest)?.aloft
    }

    pub(super) fn get(&self, quest: &str) -> Option<&Guide> {
        self.kept.get(quest)?.guide.as_ref()
    }

    /// Looks at the quest among `stops` that was looked at longest ago.
    fn follow(&mut self, names: &Names, stops: &[Stop<'_>], compass: &Compass, now: f32) -> Result<(), String> {
        if let Some(more) = self.rolled.as_ref().and_then(Job::poll) {
            self.rolled = None;
            self.grounds.join(more??);
        }
        self.kept.retain(|id, _| stops.iter().any(|s| s.0 == id));
        let seen = |id: &str| self.kept.get(id).map_or(f32::NEG_INFINITY, |k| k.seen);
        let Some((id, stop, home)) = stops.iter().min_by(|a, b| seen(a.0).total_cmp(&seen(b.0))) else { return Ok(()) };
        if now - seen(id) < ANEW_S {
            return Ok(());
        }
        let mut kept = self.kept.remove(*id).unwrap_or_default();
        kept.seen = now;
        let inside = dungeon_at(&self.dungeons, compass.feet);
        let goal = self.goal(names, (*stop, *home), kept.goal, inside, compass);
        kept.goal = goal.as_ref().map(|g| g.at);
        kept.aloft = goal.as_ref().filter(|g| g.aloft).map(|g| g.at);
        kept.guide = match goal {
            Some(goal) => self.guide(goal, inside, compass, &mut kept.walked)?,
            None => None,
        };
        self.kept.insert((*id).to_owned(), kept);
        Ok(())
    }

    fn goal(
        &self,
        Names { rules, places }: &Names,
        (stop, home): (Destination<'_>, Option<[f32; 2]>),
        kept: Option<[f32; 3]>,
        inside: Option<usize>,
        compass: &Compass,
    ) -> Option<Goal> {
        let Destination::Hunt(prey) = stop else {
            let Found { at, reach, exact, .. } = compass.find(stop)?;
            let name = compass.name(stop, places);
            let dungeon = if exact { dungeon_at(&self.dungeons, at) } else { None };
            return Some(Goal { at, dungeon, name, reach, marked: matches!(stop, Destination::Place(_)), aloft: false });
        };
        let place = prey.near.and_then(|id| compass.host.quest_place(id)).map(|p| p.at);
        let hunter = Hunter { host: compass.host, dungeons: &self.dungeons, feet: compass.feet, inside, home, near: place, kept };
        let kinds = Hunter::kinds(rules, prey);
        let Some((kind, Ground { at, dungeon, aloft })) = hunter.ground(&self.grounds, &kinds) else {
            // Nobody is known there yet: on to the place, and they come into sight.
            let Found { at, reach, .. } = compass.find(Destination::Place(prey.near?))?;
            let name = places.get(prey.near?).cloned();
            return Some(Goal { at, dungeon: None, name, reach, marked: true, aloft: false });
        };
        let name = rules.creature(kind).map(|c| &c.name).or_else(|_| rules.boss(kind).map(|b| &b.name)).ok()?;
        Some(Goal { at, dungeon, name: Some(solvane_base::words::capital(name)), reach: HUNT_M, marked: true, aloft })
    }

    /// None where [`Compass`] says all there is to say, and while a net is still being made.
    fn guide(&mut self, goal: Goal, inside: Option<usize>, compass: &Compass, walked: &mut Option<Walked>) -> Result<Option<Guide>, String> {
        let feet = compass.feet;
        let Goal { at, name, reach, .. } = goal;
        let (here, out) = match (inside, goal.dungeon) {
            (None, None) if goal.aloft && (at[1] - feet[1]).abs() > FLOOR_M => return Ok(None),
            (None, None) => {
                let left_m = flat::dist(at, feet);
                return Ok(goal.marked.then_some(Guide { name, spot: at, mark: at, left_m, way: Way::Straight, reach }));
            }
            (Some(a), there) => (a, there != Some(a)),
            (None, Some(b)) => (b, false),
        };
        let w = self.dungeons[here].clone();
        let Some(ways) = self.net(here)? else { return Ok(None) };
        let doors = compass.host.doors_open();
        if walked.as_ref().is_none_or(|k| (k.dungeon, k.to, k.out, k.doors) != (here, at, out, doors)) {
            let shut = |a, b| compass.host.shut_between(a, b);
            let walk = if out { ways.out(at, shut) } else { ways.lead(&w, at, shut) };
            *walked = walk.map(|walk| Walked { dungeon: here, to: at, out, doors, walk });
        }
        let Some(Walked { walk, .. }) = walked else { return Ok(None) };
        if inside.is_none() {
            return Ok(ways.best_way_in(walk, feet).map(|(door, _)| Guide {
                name,
                spot: door.at,
                mark: door.at,
                left_m: flat::dist(door.at, feet),
                way: Way::In(door.name.clone()),
                reach: THERE_M,
            }));
        }
        Ok(ways.next(&w, walk, feet).map(|next| {
            let last = !out && next.at == at;
            let way = if out { Way::Out } else { Way::Through };
            Guide { name, spot: next.at, mark: at, left_m: next.left_m, way, reach: if last { reach } else { THERE_M } }
        }))
    }

    fn net(&mut self, dungeon: usize) -> Result<Option<&Ways>, String> {
        if !self.nets.contains_key(&dungeon) {
            let w = self.dungeons[dungeon].clone();
            let job = Job::start("ways of a dungeon", move || Ways::of(&w)).map_err(|e| e.to_string())?;
            self.nets.insert(dungeon, Net::Making(job));
        }
        let net = self.nets.get_mut(&dungeon).expect("just put there");
        if let Net::Making(job) = net {
            let Some(made) = job.poll() else { return Ok(None) };
            *net = Net::Made(made?);
        }
        Ok(match net {
            Net::Made(ways) => Some(ways),
            Net::Making(_) => None,
        })
    }
}

impl QuestUi {
    pub fn with_guides(mut self, guides: Guides) -> Self {
        self.guides = guides;
        self
    }

    /// Once a frame, before the maps and the list are drawn.
    pub fn lead_on(&mut self, book: &QuestBook, log: &QuestLog, access: Access<'_>, compass: &Compass, now: f32) -> Result<(), String> {
        let leads = self.hud_leads(book, log, access);
        let ids = log.active.keys().map(String::as_str).chain(leads.iter().map(|l| l.quest.id.as_str()));
        let stops: Vec<_> = ids
            .filter_map(|id| {
                let lead: Option<&Lead> = leads.iter().find(|l| l.quest.id == id);
                let home = book.quest(id).and_then(|q| compass.host.quest_home(&q.giver)).map(|h| h.at);
                Some((id, compass::next_stop(book, log, lead, id)?, home))
            })
            .collect();
        self.guides.follow(&Names { rules: self.rules, places: &self.places }, &stops, compass, now)
    }

    /// The way of the quest the player follows, for the maps.
    pub fn map_goal(&self, book: &QuestBook, log: &QuestLog, access: Access<'_>) -> Option<crate::world_map::MapGoal> {
        let leads = self.hud_leads(book, log, access);
        let id = self.pages.preferred(log, &leads)?;
        let guide = self.guides.get(id)?;
        let flat = |[x, _, z]: [f32; 3]| [x, z];
        Some(crate::world_map::MapGoal {
            name: guide.name.clone().or_else(|| Some(book.quest(id)?.title.clone()))?,
            how: solvane_base::words::capital(&guide.how()),
            spot: flat(guide.spot),
            mark: flat(guide.mark),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encounters::EncountersFile;
    use crate::host::OpenGround;
    use solvane_rules::quests::Active;

    fn camps(map: &str) -> Vec<crate::encounters::Camp> {
        EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap().sources(map)
    }

    fn book() -> QuestBook {
        QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), solvane_rules::test_rules()).unwrap()
    }

    fn ui(guides: Guides) -> QuestUi {
        QuestUi::new(&solvane_base::repo::game().join("ui"), solvane_rules::test_rules(), Default::default()).unwrap().with_guides(guides)
    }

    fn on(quest: &str) -> QuestLog {
        let mut log = QuestLog::default();
        log.active.insert(quest.into(), Active::default());
        log
    }

    /// What the guide of the only quest says at `feet`, once its nets are made.
    fn ask(ui: &mut QuestUi, book: &QuestBook, log: &QuestLog, host: &Host, feet: [f32; 3], now: &mut f32) -> Option<Guide> {
        let compass = Compass { host, floor: None, givers: &[], feet, yaw: 0. };
        loop {
            *now += 1.;
            ui.lead_on(book, log, 10.into(), &compass, *now).unwrap();
            if ui.guides.nets.values().all(|n| matches!(n, Net::Made(_))) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        // Once more with every net there.
        *now += 1.;
        ui.lead_on(book, log, 10.into(), &compass, *now).unwrap();
        ui.guides.get(log.active.keys().next().unwrap()).cloned()
    }

    #[test]
    fn a_hunt_over_land_points_to_the_nearest_ground_and_stays_with_it() {
        let host = Host::new(solvane_rules::test_rules(), OpenGround, "Test", vec![]);
        let (book, log) = (book(), on("teeth_of_the_comb"));
        let shore = camps("suncoast_patch");
        let crabs: Vec<_> = (shore.iter())
            .flat_map(|c| (0..c.mobs.len()).filter(|i| c.mobs[*i].creature == "shore_crab").map(|i| c.home(i).0))
            .collect();
        let mut ui = ui(Guides::new(vec![], Grounds::of(&shore, &[], |_, _| 0.), None));
        let [x, z] = crabs[0];
        let feet = [x + 40., 0., z];
        let g = ask(&mut ui, &book, &log, &host, feet, &mut 0.).unwrap();
        let nearest = crabs.iter().map(|c| flat::dist(*c, feet)).fold(f32::MAX, f32::min);
        assert_eq!((g.way.clone(), g.name.as_deref()), (Way::Straight, Some("Shore crab")));
        assert!((g.left_m - nearest).abs() < 0.1 && g.bearing(feet, 0.).is_some());
        // Among them the player sees for themselves, and far across the world nobody is meant.
        assert_eq!(g.bearing(g.spot, 0.), None);
        assert_eq!(ask(&mut ui, &book, &log, &host, [9000., 0., 9000.], &mut 5.), None);
    }

    #[test]
    fn a_guide_says_how_far_and_by_which_way() {
        let say = |way, left_m| Guide { name: Some("Gillmother".into()), spot: [0.; 3], mark: [0.; 3], left_m, way, reach: 2. }.line();
        assert_eq!(say(Way::Through, 238.), "Gillmother: 240 m on foot.");
        assert_eq!(say(Way::In("Broken aqueduct · 6".into()), 1240.), "Gillmother: way in by Broken aqueduct, 1.2 km.");
        assert_eq!(say(Way::Out, 3.), "Gillmother: way out, 10 m.");
        assert_eq!(say(Way::Straight, 52.), "Gillmother: 50 m.");
    }

    #[test]
    #[ignore = "slow: builds the net of the whole Underways, 5 s here"]
    fn gillmother_is_led_to_from_the_road_through_the_wood_and_out_again() {
        let host = Host::new(solvane_rules::test_rules(), OpenGround, "Test", vec![]);
        let (book, mut log) = (book(), on("under_the_gills"));
        let w = Arc::new(Warren::load(&solvane_base::repo::data().join("dungeons"), "underways").unwrap());
        let dungeons = vec![w.clone()];
        let mut ui = ui(Guides::new(dungeons.clone(), Grounds::of(&camps("underways"), &dungeons, |_, _| 8.), None));
        let mut now = 0.;
        let door = ask(&mut ui, &book, &log, &host, [-1640., 8., 3469.], &mut now).unwrap();
        assert_eq!(door.way, Way::In("Broken aqueduct · 6".into()));
        // Down the ladder and on, bend by bend.
        let mut feet = w.town_entries().iter().find(|e| e.name.starts_with("Broken")).unwrap().landing();
        let mut bends = 0;
        loop {
            let g = ask(&mut ui, &book, &log, &host, feet, &mut now).unwrap();
            assert_eq!(g.way, Way::Through);
            if g.bearing(feet, 0.).is_none() {
                break;
            }
            // (The last stretch: up to her ground, not onto it.)
            feet = g.spot;
            bends += 1;
            assert!(bends < 60, "led in circles near {feet:?}");
        }
        assert!(bends > 3 && flat::dist(feet, [-1750., -56., 3542.]) < HUNT_M);
        // Done: the way out, though whoever waits stands up in the town.
        log.active.get_mut("under_the_gills").unwrap().step = 1;
        let giver = crate::townsfolk::Giver {
            id: "tiz_flux".into(), name: "Tiz Flux".into(), entity: None,
            feet: [-1600., 8., 3490.].into(), seen: [-1600., 8., 3490.].into(), yaw_deg: 0., town: "cinderwick".into(),
            in_dungeon: false,
        };
        let compass = Compass { host: &host, floor: None, givers: &[giver], feet, yaw: 0. };
        ui.lead_on(&book, &log, 10.into(), &compass, now + 1.).unwrap();
        let g = ui.guides.get("under_the_gills").unwrap();
        assert_eq!((g.way.clone(), g.name.as_deref()), (Way::Out, Some("Tiz Flux")));
    }
}
