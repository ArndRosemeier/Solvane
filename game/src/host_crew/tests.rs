//! A made-up den on open ground (`encounters/made_up_crew.json`): its home in the middle and
//! up to four pairs, each with a round of 40 m in its own direction.
use super::*;
use crate::encounters::crew::{made_up, AtLoss};
use crate::encounters::Camp;
use crate::host::{Event, LifeLook, OpenGround, PlayerId};
use solvane_rules::fight::Cause;
use solvane_rules::save::WorldSave;

const EAST: usize = 0;

struct Den {
    h: Host,
    who: PlayerId,
    told: Vec<CrewWord>,
}

fn install(h: &mut Host, crew: &Crew) {
    h.add_crews([crew]);
    for camp in crew.camps().unwrap() {
        let looks = vec![LifeLook { can: vec![], walk_mps: 2.0 }; camp.mobs.len()];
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
    let mut den = Den { h, who, told: vec![] };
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
            for e in self.h.take_events() {
                if let Event::CrewSays { word, .. } = e.event {
                    self.told.push(word);
                }
            }
        }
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
            self.h.fight.harm(u, f32::MAX, Cause::Swing);
        }
        self.run(0.1);
    }

    fn tasks(&self) -> Vec<Task> {
        let out = |i: &usize| !self.units(Some(*i)).is_empty();
        (0..self.band().walks.len()).filter(out).map(|i| self.band().walks[i].task).collect()
    }
}

#[test]
fn each_density_has_its_pairs_and_they_take_turns_outside() {
    for (density, people, pairs) in [(Population::Low, 4, 1), (Population::Normal, 6, 2), (Population::High, 10, 4)] {
        let mut d = den(density, &made_up());
        assert_eq!((d.up(), d.tasks().len()), (people, pairs), "{density:?}");
        let (mut far, mut home) = (vec![false; pairs], vec![false; pairs]);
        for _ in 0..80 {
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
fn at_supper_everybody_is_at_home() {
    let mut d = den(Population::High, &made_up());
    d.h.set_hour(20.0);
    d.until(60.0, |d| d.tasks() == [Task::Rest; 4]);
    d.run(60.0);
    assert_eq!(d.tasks(), [Task::Rest; 4]);
    d.h.set_hour(22.0);
    d.until(30.0, |d| d.tasks().contains(&Task::Round));
}

/// The way through a visit, at each density: a pair does not come home, the next one looks
/// for it and finds it, one who is nearly beaten runs home, and pair after pair hunts.
#[test]
fn a_den_misses_searches_finds_is_warned_hunts_and_calms_down() {
    for density in [Population::Low, Population::Normal, Population::High] {
        let mut d = den(density, &made_up());
        d.until(80.0, |d| flat::dist(d.head(EAST), [0.; 3]) > 35.0);
        if density == Population::Low {
            // One of the only pair falls. The other finds them, and goes on alone.
            let first = d.units(Some(EAST))[0];
            d.h.fight.harm(first, f32::MAX, Cause::Swing);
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
        let hp = d.h.fight.max_hp(runner);
        d.h.fight.harm(runner, hp * 0.9, Cause::Swing);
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
        for _ in 0..60 {
            d.run(1.0);
            assert!(d.tasks().iter().filter(|t| **t == Task::Hunt).count() <= 1, "one pair at a time");
        }
        let calm_s = d.h.rules.ai.crew.calm_s;
        d.h.crews.by_id.get_mut("den").unwrap().crew.at_loss = AtLoss::Hold;
        d.until(calm_s, |d| d.told.last() == Some(&CrewWord::CalmsDown));
        assert!(d.band().alarm.is_none() && d.units(None).iter().all(|u| !d.h.fight.alarmed(*u)));
        d.until(120.0, |d| d.tasks().contains(&Task::Round));
    }
}

#[test]
fn whoever_is_held_fast_does_not_get_home() {
    let mut d = den(Population::Low, &made_up());
    d.until(80.0, |d| flat::dist(d.head(EAST), [0.; 3]) > 35.0);
    let (runner, foe) = (d.units(Some(EAST))[0], d.h.player(d.who).unwrap().unit);
    d.h.fight.aggro(runner, foe);
    let hp = d.h.fight.max_hp(runner);
    d.h.fight.harm(runner, hp * 0.9, Cause::Swing);
    d.until(2.0, |d| d.h.crews.runs_home(runner));
    d.h.fight.harm(runner, f32::MAX, Cause::Swing);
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
    let long = d.h.rules.ai.crew.at_loss_s;
    d.until(long + 10.0, |d| d.told.contains(&CrewWord::Leaves));
    assert!(d.told.contains(&CrewWord::Hunts), "until then they hunted");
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
    d.until(80.0, |d| flat::dist(d.head(EAST), [0.; 3]) > 35.0);
    d.slay(Some(EAST));
    d.until(200.0, |d| d.told.contains(&CrewWord::FindsBody));
    let camp = d.h.camp_ids["den"];
    d.h.crew_alarmed(camp, [30., 0., 0.]);
    d.run(20.0);
    let save = d.h.world_save(WorldSave::new("w", "w", 0), 0., 0, "t");
    let text = serde_json::to_string(&save).unwrap();

    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Den", vec![]);
    install(&mut h, &made_up());
    h.restore_world(&WorldSave::from_json(&text, "t").unwrap());
    let who = h.join("Ava", [120., 0., 120.], 0.);
    let mut again = Den { h, who, told: vec![] };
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
    d.run(30.0);
    assert_eq!(before, d.band().walks.iter().map(|w| w.until).collect::<Vec<_>>());
    d.h.put_player(d.who, [120., 0., 120.], 0.);
    d.run(1.0);
    assert_eq!(d.up(), 10);
    let away = (0..4).filter(|i| flat::dist(d.head(*i), [0.; 3]) > 10.0).count();
    assert!((1..4).contains(&away), "some outside, some at home: {away}");
}
