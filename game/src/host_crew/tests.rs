//! A made-up den on open ground (`encounters/made_up_crew.json`): its home in the middle and
//! up to four pairs, each with a round of 40 m in its own direction.
use super::*;
use crate::encounters::crew::{made_up, AtLoss};
use crate::encounters::Camp;
use crate::host::net::Publisher;
use crate::host::{Event, LifeLook, OpenGround, PlayerId};
use solvane_rules::save::WorldSave;

const EAST: usize = 0;

struct Den {
    h: Host,
    who: PlayerId,
    told: Vec<CrewWord>,
    /// What a guest is to hear.
    net: Vec<crate::host::Stamped>,
}

fn install(h: &mut Host, crew: &Crew) {
    h.add_crews([crew]);
    for camp in crew.camps().unwrap() {
        let looks = vec![LifeLook { can: vec![], walk_mps: 4.0 }; camp.mobs.len()];
        h.register_sleepy_camp(Camp { sleeps: true, ..camp }, None, looks, |_, _, _| Ok(0.0)).unwrap();
    }
}

/// The visitor stands 120 m off, near enough that the den is awake.
fn den(density: Population, crew: &Crew) -> Den {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Den", vec![]);
    h.set_crew_density(density);
    install(&mut h, crew);
    let who = h.join("Ava", [120., 0., 120.], 0.);
    h.fight.set_unhurt(h.player(who).unwrap().unit, true);
    let mut den = Den { h, who, told: vec![], net: vec![] };
    den.run(1.0);
    den
}

impl Den {
    /// The world goes on for `s` seconds, and everybody walks where they are told to.
    fn run(&mut self, s: f32) {
        for _ in 0..(s * TICK_HZ) as usize {
            self.h.tick();
            let all: Vec<UnitId> = self.h.mobs.awake().iter().copied().collect();
            for u in all {
                let Some(o) = self.h.mob_order(u, 1.0 / TICK_HZ) else { continue };
                let feet = o.teleport.unwrap_or(self.h.mobs[&u].feet);
                self.h.report_mob(u, [0, 1, 2].map(|i| feet[i] + o.velocity[i] / TICK_HZ), false);
            }
            self.net.extend(self.h.take_net_events());
            for e in self.h.take_events() {
                if let Event::CrewSays { word, .. } = e.event {
                    self.told.push(word);
                }
            }
        }
    }

    /// Time in which nothing happens but waiting.
    fn skip(&mut self, s: f32) {
        self.h.tick += (s * TICK_HZ) as u64;
        self.run(0.1);
    }

    /// Runs until `done`, at most `most` seconds. How long it took.
    fn until(&mut self, most: f32, done: impl Fn(&Den) -> bool) -> f32 {
        for half in 0..(most * 2.0) as usize {
            if done(self) {
                return half as f32 * 0.5;
            }
            self.run(0.5);
        }
        panic!("not within {most} s: told {:?}, walks {:?}", self.told, self.band().walks);
    }

    fn band(&self) -> &Band {
        &self.h.crews.by_id["den"]
    }

    fn units(&self, pair: Option<usize>) -> Vec<UnitId> {
        self.h.crew_units(self.band(), pair)
    }

    fn up(&self) -> usize {
        self.band().parts().map(|p| self.units(p).len()).sum()
    }

    fn head(&self, pair: usize) -> Pos {
        let camp = self.h.crew_camp(self.band(), Some(pair)).unwrap();
        self.h.patrols[&camp].at
    }

    fn slay(&mut self, pair: Option<usize>) {
        for u in self.units(pair) {
            self.h.cheat_wound(u, 0.0);
        }
        self.run(0.1);
    }

    fn tasks(&self) -> Vec<Task> {
        let out = |i: &usize| !self.units(Some(*i)).is_empty();
        (0..self.band().walks.len()).filter(out).map(|i| self.band().walks[i].task).collect()
    }
}

#[test]
#[ignore = "slow: plays a den for 50 seconds, near 100 ms"]
fn each_density_has_its_pairs_and_they_take_turns_outside() {
    for (density, people, pairs) in [(Population::Low, 4, 1), (Population::Normal, 6, 2), (Population::High, 10, 4)] {
        let mut d = den(density, &made_up());
        assert_eq!((d.up(), d.tasks().len()), (people, pairs), "{density:?}");
        if density != Population::Normal {
            continue;
        }
        let (mut far, mut home) = (vec![false; pairs], vec![false; pairs]);
        for _ in 0..50 {
            d.run(1.0);
            for i in 0..pairs {
                let from_home = flat::dist(d.head(i), [0.; 3]);
                far[i] |= from_home > 38.0;
                home[i] |= d.band().walks[i].task == Task::Rest;
            }
        }
        assert!(far.iter().all(|f| *f) && home.iter().all(|h| *h), "{density:?}: {far:?} {home:?}");
        assert!(d.told.is_empty(), "nothing is wrong: {:?}", d.told);
    }
}

#[test]
fn a_pair_that_is_sent_somewhere_looks_round_there_and_goes_home() {
    let mut d = den(Population::Low, &made_up());
    let camp = d.h.crew_camp(d.band(), Some(EAST)).unwrap();
    let far = made_up().pairs[EAST].round[1];
    assert!(d.h.send_crew_pair(camp, far) && !d.h.send_crew_pair(camp, far));
    d.until(120.0, |d| flat::dist(d.head(EAST), far) < 0.1);
    d.run(5.0);
    assert_eq!(d.tasks(), [Task::Errand]);
    d.until(20.0, |d| d.tasks() == [Task::Home]);
    d.until(120.0, |d| d.tasks() == [Task::Rest]);
}

/// Whoever is inside hears a pair come home, from where it turns, and never one after the other.
#[test]
fn a_crew_that_calls_is_heard_on_its_way_home() {
    let crew = Crew { calls: true, ..made_up() };
    let mut d = den(Population::Normal, &crew);
    d.until(80.0, |d| d.told == [CrewWord::Calls]);
    assert!((0..2).any(|i| flat::dist(d.head(i), [0.; 3]) > 30.0));
    d.run(20.0);
    assert_eq!(d.told, [CrewWord::Calls]);
}

#[test]
fn a_crew_has_words_for_everything_and_those_that_call_have_a_voice_for_it() {
    use CrewWord::*;
    let rules = solvane_rules::test_rules();
    let animal = ["animal".to_string()];
    for word in [RunsHome, FindsBody, Searches, Hunts, CalmsDown, Leaves, CarriesOff, Hatches, GetsUp, Calls, Scents, Feeds, Drops, Wakes, Pipes, Slackens, Listens, ComesOut, Pounds, BreaksLoose, HearsThem, Rings] {
        let says = |tags| rules.ai.crew.says(tags, word.key()).unwrap();
        assert!(says(&[]) != says(&animal) || matches!(word, Hatches | GetsUp | Calls | Scents | Feeds | Drops | Wakes | Pipes | Slackens | Listens | ComesOut | Pounds | BreaksLoose | HearsThem | Rings), "{word:?}");
    }
    let data = solvane_base::repo::data();
    let sounds = crate::sounds::SoundBook::load(solvane_base::repo::game()).unwrap();
    let all = crate::encounters::EncountersFile::load(&data.join("encounters.json")).unwrap();
    for crew in all.maps.values().flat_map(|m| &m.crews).filter(|c| c.calls || c.scents || c.bell_s.is_some()) {
        let pairs = crew.pairs.iter().flat_map(|p| &p.mobs);
        for m in if crew.bell_s.is_some() { crew.home.mobs.iter().collect::<Vec<_>>() } else { pairs.collect() } {
            let family = &rules.creature(&m.creature).unwrap().family;
            assert!(sounds.creature_voice(&m.creature, family).unwrap().far.is_some(), "{}: {} has no far call", crew.id, m.creature);
        }
    }
}

/// Blood draws the next of them, alone and only once it has smelled it. It feeds, half blind, and
/// goes home. While one is on its way or fights, no other comes.
#[test]
#[ignore = "slow: plays several beasts coming and going home, near 100 ms"]
fn blood_draws_beasts_one_after_the_other() {
    let mut crew = Crew { scents: true, at_loss: AtLoss::Hold, ..made_up() };
    crew.pairs.iter_mut().for_each(|p| p.mobs.truncate(1));
    let mut d = den(Population::High, &crew);
    d.run(1.0);
    let (pairs, scent_s) = (d.band().walks.len(), d.h.rules.ai.crew.scent_s);
    d.slay(Some(EAST));
    d.run(scent_s - 3.0);
    assert!(d.told.is_empty(), "nobody has smelled it yet: {:?}", d.told);
    let hunts = |d: &Den| (0..pairs).filter(|i| d.band().walks[*i].task == Task::Blood).collect::<Vec<_>>();
    d.until(5.0, |d| d.told == [CrewWord::Scents]);
    let next = hunts(&d)[0];
    // More blood while it is on its way brings nobody else.
    d.slay(Some((1..pairs).find(|i| *i != next).unwrap()));
    d.until(120.0, |d| d.told == [CrewWord::Scents, CrewWord::Feeds]);
    assert_eq!(hunts(&d), [next]);
    let beast = d.h.mobs[&d.units(Some(next))[0]].clone();
    assert!(d.h.crew_notice_mult(&beast) < 0.6, "its head is down");
    d.until(60.0, |d| d.band().walks[next].task == Task::Home);
    assert_eq!(d.h.crew_notice_mult(&beast), 1.0);
    d.until(60.0, |d| d.told.last() == Some(&CrewWord::Scents));
    assert!(d.band().alarm.is_none() && !d.told.contains(&CrewWord::Searches));
}

/// One pair at a time has the watch. The bell sends the next, also after a visitor, and once nobody is
/// left to strike it, everybody stays at home.
#[test]
fn the_bell_calls_the_next_watch_and_nobody_comes_without_it() {
    let crew = Crew { bell_s: Some(60.), ..made_up() };
    let mut d = den(Population::High, &crew);
    let out = |d: &Den, task| (0..4).filter(|i| d.band().walks[*i].task == task).collect::<Vec<_>>();
    assert_eq!(out(&d, Task::Round), [0], "the first watch is out already");
    let back = d.until(40., |d| out(d, Task::Round).is_empty());
    d.skip(57. - back);
    d.until(15., |d| d.told == [CrewWord::Rings]);
    d.run(1.);
    assert_eq!(out(&d, Task::Round), [1]);
    let foe = d.h.player(d.who).unwrap().unit;
    d.h.crew_alarmed(d.h.camp_ids["den"], d.h.fight.unit(foe).pos());
    d.run(5.);
    d.skip(48.);
    assert!(out(&d, Task::Hunt).is_empty() && d.told == [CrewWord::Rings], "nobody comes before the bell");
    d.until(15., |d| d.told == [CrewWord::Rings, CrewWord::Rings, CrewWord::Hunts]);
    assert_eq!(out(&d, Task::Hunt), [2]);
    [None, Some(1), Some(2)].into_iter().for_each(|pair| d.slay(pair));
    for _ in 0..3 {
        d.skip(50.);
        d.run(1.);
    }
    assert_eq!(d.told.iter().filter(|w| **w == CrewWord::Rings).count(), 2, "nobody is left to strike it");
    // (Those who died out there are never told that it is over.)
    assert!(d.tasks().iter().all(|t| !matches!(t, Task::Hunt | Task::Round)), "{:?}", d.tasks());
}

/// Three households along a street that runs west to east, each 8 m back from it.
fn street() -> Crew {
    let mut crew = made_up();
    crew.pairs.truncate(3);
    for (i, p) in crew.pairs.iter_mut().enumerate() {
        let x = i as f32 * 14.;
        p.from = Population::Low;
        p.mobs.truncate(1);
        p.round = vec![[x, 0., 8.], [x, 0., 0.], [if i == 2 { 14. } else { x + 14. }, 0., 0.]];
        p.rest_s = 1.0e5;
    }
    crew.home.at = [14., 0., -60.];
    Crew { neighbours: Some(Default::default()), at_loss: AtLoss::Hold, home_hours: vec![], ..crew }
}

/// The visitor fights somebody of the first house for a while and wins. One neighbour hears it and
/// comes, and only then the next; whoever is shut in pounds on the door and stays.
#[test]
fn a_fight_in_the_street_brings_one_neighbour_after_the_other() {
    use solvane_areas::dungeon::{DoorBar, DoorLook, DoorOpens, DoorSide, DoorSpec};
    let mut d = den(Population::Low, &street());
    d.run(1.0);
    let ai = d.h.rules.ai.crew.clone();
    assert_eq!(d.tasks(), [Task::Rest; 3]);
    let foe = d.h.player(d.who).unwrap().unit;
    let first = d.units(Some(0))[0];
    d.h.fight.aggro(first, foe);
    d.run(ai.noise_s - 1.0);
    assert!(d.told.is_empty(), "too short to be heard: {:?}", d.told);
    d.until(3.0, |d| d.told == [CrewWord::Listens]);
    d.slay(Some(0));
    d.run(ai.comes_s - 2.0);
    assert_eq!(d.tasks(), [Task::Rest; 2]);
    d.until(5.0, |d| d.told == [CrewWord::Listens, CrewWord::ComesOut]);
    assert_eq!(d.tasks(), [Task::Errand, Task::Rest]);
    assert!(d.band().alarm.is_none());

    // The next fight, with the one who came, is heard by the last house. Its door is barred.
    d.told.clear();
    let spec = DoorSpec {
        opens: DoorOpens::Hand { from: None, blows: 1 },
        close: "Shut the door".into(),
        look: DoorLook::Planks,
        bar: Some(DoorBar { side: DoorSide::Behind, outside: "Throw yourself against it".into(), lay: "Lay the board".into(), down: true, blows: 3 }),
        used_by: vec!["den_north".into()],
        ..DoorSpec::keyed("unused".into(), "key".into())
    };
    let door = crate::host::Mechanism::door("board", [28., 0., 4.], 0., [2.8, 3.2], &spec, false).across(Some([6., 5.]));
    d.h.install_mechanism(door).unwrap();
    let second = d.units(Some(1))[0];
    d.h.fight.aggro(second, foe);
    d.until(ai.noise_s + 2.0, |d| d.told == [CrewWord::Listens]);
    d.slay(Some(1));
    d.until(ai.comes_s + 2.0, |d| d.told == [CrewWord::Listens, CrewWord::Pounds]);
    d.run(5.0);
    assert_eq!(d.tasks(), [Task::Rest]);
}

/// One enemy who takes long is joined by a neighbour, two are not.
#[test]
fn a_long_fight_brings_one_more_and_a_roll_call_fetches_at_once() {
    let mut crew = street();
    crew.neighbours = Some(crate::encounters::crew::Neighbours { called_by: Some("den".into()) });
    let mut d = den(Population::Low, &crew);
    let joins_s = d.h.rules.ai.crew.joins_s;
    // Within earshot: a fight that is dragged off is over for the street.
    let who = d.who;
    d.h.put_player(who, [0., 0., 5.], 0.);
    let foe = d.h.player(who).unwrap().unit;
    let first = d.units(Some(0))[0];
    d.h.fight.aggro(first, foe);
    d.run(joins_s - 2.0);
    assert_eq!(d.told, [CrewWord::Listens]);
    d.until(5.0, |d| d.told.last() == Some(&CrewWord::ComesOut));
    d.slay(Some(0));
    d.slay(Some(1));
    let home = d.h.camp_ids["den"];
    d.until(120.0, |d| d.tasks() == [Task::Rest]);
    d.told.clear();
    assert!(d.h.street_answers(home, foe));
    d.until(2.0, |d| d.told == [CrewWord::ComesOut]);
}

#[test]
fn neighbours_live_apart_and_meet_outside() {
    assert!(street().camps().is_ok());
    let mut apart = street();
    apart.pairs[2].round = vec![[28., 0., 8.], [28., 0., 40.]];
    assert!(apart.camps().unwrap_err().to_string().contains("meet out of doors"));
    let net = Net::of(&street());
    // The point nearest a fireside is the doorstep.
    assert_eq!(net.points[net.nearest([14., 0., 7.])], [14., 0., 0.]);
}

#[test]
fn at_supper_everybody_is_at_home() {
    let mut d = den(Population::High, &made_up());
    d.h.set_hour(20.0);
    d.until(60.0, |d| d.tasks() == [Task::Rest; 4]);
    d.skip(60.0);
    assert_eq!(d.tasks(), [Task::Rest; 4]);
    d.h.set_hour(22.0);
    d.until(30.0, |d| d.tasks().contains(&Task::Round));
}

/// The way through a visit: a pair does not come home, the next one looks
/// for it and finds it, one who is nearly beaten runs home, and pair after pair hunts.
// Over budget: it alone plays a whole visit, which is what a crew is for.
#[test]
fn a_den_misses_searches_finds_is_warned_hunts_and_calms_down() {
    story(Population::Normal);
}

#[test]
#[ignore = "slow: the same visit twice more"]
fn so_does_a_den_at_low_and_at_high_density() {
    story(Population::Low);
    story(Population::High);
}

fn story(density: Population) {
    {
        let mut d = den(density, &made_up());
        d.until(80.0, |d| flat::dist(d.head(EAST), [0.; 3]) > 35.0);
        if density == Population::Low {
            // One of the only pair falls. The other finds them, and goes on alone.
            let first = d.units(Some(EAST))[0];
            d.h.cheat_wound(first, 0.0);
            d.until(5.0, |d| d.told == [CrewWord::FindsBody]);
        } else {
            d.slay(Some(EAST));
            d.until(120.0, |d| d.told == [CrewWord::Searches]);
            d.until(60.0, |d| d.told == [CrewWord::Searches, CrewWord::FindsBody]);
        }
        assert!(d.band().uneasy(d.h.time_s()) && d.band().alarm.is_none());
        d.told.clear();

        // One of the next pair, met far from home and nearly beaten.
        let pair = if density == Population::Low { EAST } else { 1 };
        d.until(200.0, |d| d.band().walks[pair].task == Task::Round && flat::dist(d.head(pair), [0.; 3]) > 30.0);
        let runner = d.units(Some(pair))[0];
        let foe = d.h.player(d.who).unwrap().unit;
        d.h.fight.aggro(runner, foe);
        d.h.cheat_wound(runner, 0.1);
        d.until(2.0, |d| d.told == [CrewWord::RunsHome]);
        let began = flat::dist(d.h.mobs[&runner].feet, [0.; 3]);
        let took = d.until(40.0, |d| d.band().alarm.is_some());
        let (pace, own) = ((began - 8.0) / took, d.h.fight.speed(foe));
        assert!(pace < own * 0.85, "a visitor catches up: {pace} against {own} m/s");
        assert!(d.units(None).iter().all(|u| d.h.fight.alarmed(*u)) && d.units(None).len() == 2);

        // It is called off, so that only what the den decides is left.
        for u in d.units(Some(pair)) {
            d.h.fight.reset(u);
        }
        d.h.fight.set_aggro_off(foe, true);
        d.until(60.0, |d| d.told.contains(&CrewWord::Hunts));
        for _ in 0..30 {
            d.run(1.0);
            assert!(d.tasks().iter().filter(|t| **t == Task::Hunt).count() <= 1, "one pair at a time");
        }
        let calm_s = d.h.rules.ai.crew.calm_s;
        d.h.crews.by_id.get_mut("den").unwrap().crew.at_loss = AtLoss::Hold;
        d.skip(calm_s - 60.0);
        d.until(60.0, |d| d.told.last() == Some(&CrewWord::CalmsDown));
        assert!(d.band().alarm.is_none() && d.units(None).iter().all(|u| !d.h.fight.alarmed(*u)));
        d.until(120.0, |d| d.tasks().contains(&Task::Round));
    }
}

fn far_camp(d: &mut Den, camp: Camp) -> Vec<UnitId> {
    let (id, looks) = (camp.id.clone(), vec![LifeLook { can: vec![], walk_mps: 4.0 }; camp.mobs.len()]);
    d.h.register_sleepy_camp(Camp { sleeps: true, ..camp }, None, looks, |_, _, _| Ok(0.0)).unwrap();
    d.run(1.0);
    d.h.camp_mobs[&d.h.camp_ids[&id]].clone()
}

/// Nobody can hurt them or be hurt by them. With their guards dead they run out and are gone,
/// and the crew hears it.
#[test]
fn prisoners_work_until_their_guards_are_dead_and_then_run() {
    let mut d = den(Population::Low, &made_up());
    let gang = serde_json::json!({"id": "gang", "name": "Gang", "guards": ["den"], "yaw_deg": 180.0, "heard_by": "den",
        "mobs": [{"creature": "quarry_thrall", "level": 18}, {"creature": "quarry_thrall", "level": 18, "at": [2.0, 0.0]}],
        "way": [[30.0, 0.0, 30.0], [60.0, 0.0, 30.0], [60.0, 0.0, 50.0]]});
    let gang: crate::encounters::captives::Captives = serde_json::from_value(gang).unwrap();
    let units = far_camp(&mut d, gang.camp().unwrap());
    let foe = d.h.player(d.who).unwrap().unit;
    let second = d.h.mobs[&units[1]].feet;
    assert!(flat::dist(second, [32., 0., 30.]) < 0.1, "two metres to its right, as it faces north: {second:?}");
    assert!(units.iter().all(|u| d.h.mobs[u].act == solvane_rules::world_rules::LifeAct::Work));
    assert!(units.iter().all(|u| !d.h.fight.foes(foe, *u) && !d.h.fight.foes(*u, foe)));
    d.run(3.0);
    assert!(d.told.is_empty() && flat::dist(d.h.mobs[&units[0]].feet, [30., 0., 30.]) < 0.1);
    d.slay(None);
    d.until(3.0, |d| d.told.contains(&CrewWord::BreaksLoose) && d.told.contains(&CrewWord::HearsThem));
    d.until(40.0, |d| units.iter().all(|u| !d.h.mobs.contains_key(u)));
    d.run(2.0);
    assert!(d.h.camp_mobs.get(&d.h.camp_ids["gang"]).is_none_or(|u| u.is_empty()), "they do not come back to it");
}

/// A post of its own, high over the den: its whistle is the den's alarm.
#[test]
fn a_post_warns_the_crew_it_belongs_to() {
    let mut d = den(Population::Low, &made_up());
    let post = Camp { warns: Some("den".into()), ..Camp::post("post".into(), "Post".into(), [50., 0.], "quarry_slinger".into(), 18) };
    let watcher = far_camp(&mut d, post)[0];
    let foe = d.h.player(d.who).unwrap().unit;
    d.h.fight.aggro(watcher, foe);
    d.until(8.0, |d| d.band().alarm.is_some());
}

#[test]
fn whoever_is_held_fast_does_not_get_home() {
    let mut d = den(Population::Low, &made_up());
    d.until(80.0, |d| flat::dist(d.head(EAST), [0.; 3]) > 35.0);
    let (runner, foe) = (d.units(Some(EAST))[0], d.h.player(d.who).unwrap().unit);
    d.h.fight.aggro(runner, foe);
    d.h.cheat_wound(runner, 0.1);
    d.until(2.0, |d| d.h.crews.runs_home(runner));
    d.h.cheat_wound(runner, 0.0);
    d.run(1.0);
    assert!(!d.h.crews.runs_home(runner) && d.band().alarm.is_none(), "the dead warn nobody");
}

#[test]
fn a_call_never_brings_more_than_a_handful_into_one_fight() {
    let mut d = den(Population::High, &made_up());
    d.h.set_hour(20.0);
    d.until(60.0, |d| d.tasks() == [Task::Rest; 4]);
    let foe = d.h.player(d.who).unwrap().unit;
    let one = d.units(None)[0];
    d.h.fight.aggro(one, foe);
    d.run(0.2);
    let fight = d.band().parts().flat_map(|p| d.units(p)).filter(|u| d.h.fight.unit(*u).engaged()).count();
    assert!((2..=3).contains(&fight), "{fight} of ten");
}

#[test]
fn at_a_loss_they_leave_and_are_away_like_the_dead() {
    let mut d = den(Population::Normal, &made_up());
    d.slay(Some(EAST));
    let foe = d.h.player(d.who).unwrap().unit;
    d.h.fight.set_aggro_off(foe, true);
    let camp = d.h.camp_ids["den"];
    d.h.crew_alarmed(camp, [30., 0., 0.]);
    d.until(20.0, |d| d.told.contains(&CrewWord::Hunts));
    d.skip(d.h.rules.ai.crew.at_loss_s);
    d.until(10.0, |d| d.told.contains(&CrewWord::Leaves));
    d.until(90.0, |d| d.up() == 0);
    d.run(1.0);
    assert!(d.band().leaving.is_none() && d.band().alarm.is_none());
    let save = d.h.world_save(WorldSave::new("w", "w", 0), 0., 0, "t");
    let away: Vec<_> = save.dead.iter().filter(|m| m.respawn_in_s > d.h.rules.ai.crew.absent_s - 60.0).collect();
    assert_eq!(away.len(), 4, "{:?}", save.dead);
}

#[test]
fn a_save_keeps_the_alarm_and_what_they_know() {
    let mut d = den(Population::Normal, &made_up());
    d.slay(Some(EAST));
    d.until(10.0, |d| d.told.contains(&CrewWord::FindsBody));
    let camp = d.h.camp_ids["den"];
    d.h.crew_alarmed(camp, [30., 0., 0.]);
    d.skip(20.0);
    let save = d.h.world_save(WorldSave::new("w", "w", 0), 0., 0, "t");
    let text = serde_json::to_string(&save).unwrap();

    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Den", vec![]);
    install(&mut h, &made_up());
    h.restore_world(&WorldSave::from_json(&text, "t").unwrap());
    let who = h.join("Ava", [120., 0., 120.], 0.);
    let mut again = Den { h, who, told: vec![], net: vec![] };
    again.run(1.0);
    let (a, b) = (d.band().alarm.unwrap(), again.band().alarm.unwrap());
    assert!((b.since - again.h.time_s() + 20.0).abs() < 3.0 && a.seen == b.seen);
    assert!(again.band().known.contains(&EAST) && again.units(Some(EAST)).is_empty());
    assert!(again.units(None).iter().all(|u| again.h.fight.alarmed(*u)), "who wakes under an alarm knows of it");
    again.until(60.0, |d| d.told.contains(&CrewWord::Hunts));
}

#[test]
fn a_sleeping_den_costs_nothing_and_wakes_where_the_clock_says() {
    let mut d = den(Population::High, &made_up());
    d.h.put_player(d.who, [900., 0., 0.], 0.);
    d.run(2.0);
    assert_eq!((d.up(), d.h.awake_camps.len()), (0, 0));
    let before = d.band().walks.iter().map(|w| w.until).collect::<Vec<_>>();
    d.skip(30.0);
    assert_eq!(before, d.band().walks.iter().map(|w| w.until).collect::<Vec<_>>());
    d.h.put_player(d.who, [120., 0., 120.], 0.);
    d.run(1.0);
    assert_eq!(d.up(), 10);
    let away = (0..4).filter(|i| flat::dist(d.head(*i), [0.; 3]) > 10.0).count();
    assert!((1..4).contains(&away), "some outside, some at home: {away}");
}

#[test]
fn a_guest_sees_the_runner_and_hears_what_the_den_does() {
    let mut d = den(Population::Low, &made_up());
    d.until(80.0, |d| flat::dist(d.head(EAST), [0.; 3]) > 30.0);
    d.h.journal.keep_for_guests(true);
    let mut net = Publisher::new();
    let snap = net.snapshot(&d.h, 0.);
    let mut guest = Host::from_snapshot(solvane_rules::test_rules(), OpenGround, "Den", vec![], None, &snap, d.who).unwrap();
    let (runner, foe) = (d.units(Some(EAST))[0], d.h.player(d.who).unwrap().unit);
    d.h.fight.aggro(runner, foe);
    d.h.cheat_wound(runner, 0.1);
    let mut heard = vec![];
    for _ in 0..40 {
        d.run(0.5);
        let events = std::mem::take(&mut d.net);
        guest.apply_tick(&net.tick(&d.h, &events, 0.), d.who).unwrap();
        heard.extend(guest.take_events().into_iter().filter_map(|e| match e.event {
            Event::CrewSays { word, by } if by == runner => Some("runs").filter(|_| word == CrewWord::RunsHome),
            Event::AlarmRaised { .. } => Some("alarm"),
            _ => None,
        }));
        if d.band().alarm.is_some() {
            break;
        }
    }
    assert_eq!(heard, ["runs", "alarm"]);
    assert!(flat::dist(guest.mob(runner).unwrap().feet, d.h.mobs[&runner].feet) < 1.0);
}

#[test]
fn a_veiled_pair_shimmers_until_it_is_about_to_strike() {
    let mut crew = made_up();
    crew.pairs[EAST].veiled = true;
    let mut den = den(Population::Low, &crew);
    let camp = den.h.camp_ids["den_east"];
    let units = den.h.camp_mobs[&camp].clone();
    den.run(1.0);
    assert!(units.iter().all(|u| den.h.goes_veiled(*u)), "both go veiled");
    let home = den.h.camp_mobs[&den.h.camp_ids["den"]].clone();
    assert!(home.iter().all(|u| !den.h.goes_veiled(*u)), "whoever is at home does not");
    let me = den.h.player(den.who).unwrap().unit;
    let first = units[0];
    den.h.fight.aggro(first, me);
    den.run(1.0);
    assert!(den.h.goes_veiled(first), "it comes on under its veil");
    let feet = den.h.mobs[&first].feet;
    den.h.put_player(den.who, [feet[0] + 2.0, feet[1], feet[2]], 0.);
    den.run(0.6);
    assert!(!den.h.goes_veiled(first), "and shows itself as it strikes");
}
