//! Getting away from each kind of enemy, on open ground.
use crate::host::{Host, Kit, Motion, OpenGround, PlayerId, UnitId, TICK_HZ};
use solvane_base::flat;
use solvane_rules::{test_rules, Rules};

/// How long somebody takes to turn and run once they are noticed.
const REACTS_S: f32 = 0.7;

struct Chase {
    h: Host,
    who: PlayerId,
    mob: UnitId,
}

/// How a chase went, from the moment they were noticed.
#[derive(Debug)]
struct Ran {
    /// How far the enemy came from where the fight began (m).
    mob_m: f32,
    player_m: f32,
    seconds: f32,
    /// The share of their health it cost.
    cost: f32,
}

impl Chase {
    fn new(creature: &str, level: u32) -> Self {
        let mut h = Host::new(test_rules(), OpenGround, "Heath", vec![]);
        let who = h.join_as("Ava", Kit::new("cleric", "human", 10), [40., 0., 0.], 0.).unwrap();
        let mob = h.spawn_mob(creature, level, [0.; 3], 0., 0, 0).unwrap();
        Self { h, who, mob }
    }

    fn feet(&self) -> [f32; 3] {
        self.h.player(self.who).unwrap().feet
    }

    /// One step: the player goes along x and z at that pace, enemies as they are ordered.
    fn step(&mut self, vx: f32, vz: f32) {
        let dt = 1.0 / TICK_HZ;
        let [x, y, z] = self.feet();
        let feet = [x + vx * dt, y, z + vz * dt];
        self.h.report_motion(self.who, Motion { feet, velocity: [vx, 0., vz], grounded: true, ..Default::default() });
        self.h.tick();
        let units: Vec<UnitId> = self.h.mobs().map(|m| m.unit).collect();
        for u in units {
            let Some(o) = self.h.mob_order(u, dt) else { continue };
            let at = o.teleport.unwrap_or(self.h.mob(u).unwrap().feet);
            self.h.report_mob(u, [at[0] + o.velocity[0] * dt, at[1], at[2] + o.velocity[2] * dt], false);
        }
    }

    fn after(&self) -> bool {
        self.h.fight().unit(self.mob).engaged()
    }

    /// They walk up to it, it notices them, and they turn and run until it lets go.
    fn run_for_it(&mut self, limit_s: f32) -> Option<Ran> {
        let run = self.h.rules().combat.run_speed;
        while !self.after() {
            self.step(-run, 0.);
            assert!(self.feet()[0] > 0., "nobody noticed them");
        }
        for _ in 0..(REACTS_S * TICK_HZ) as usize {
            self.step(0., 0.);
        }
        let from = self.feet();
        let (mut far, mut t) = (0f32, REACTS_S);
        while self.after() {
            self.step(run, 0.);
            t += 1.0 / TICK_HZ;
            far = far.max(self.h.mob(self.mob).unwrap().ran_m());
            if t > limit_s {
                return None;
            }
        }
        let u = self.h.fight().unit(self.h.player(self.who).unwrap().unit);
        let cost = 1.0 - u.hp() / self.h.fight().max_hp(self.h.player(self.who).unwrap().unit);
        Some(Ran { mob_m: far, player_m: flat::dist(from, self.feet()), seconds: t, cost })
    }
}

/// A creature of the open land with each pace, about level 10.
fn of_each_pace(r: &Rules) -> Vec<(&String, &str)> {
    let lives = |c: &&solvane_rules::bestiary::CreatureDef| c.levels[0] <= 11 && c.levels[1] >= 9 && !c.captive && !c.seabed && c.faction.is_none();
    let pace = |c: &solvane_rules::bestiary::CreatureDef| c.pace.clone().unwrap_or_else(|| r.family(&c.family).unwrap().pace.clone());
    (r.mobs.paces.kinds.keys())
        .map(|p| {
            let c = r.bestiary.creatures.iter().filter(lives).find(|c| &pace(c) == p);
            (p, c.unwrap_or_else(|| panic!("nobody of level 10 is {p}")).id.as_str())
        })
        .collect()
}

#[test]
fn who_runs_far_enough_is_free_of_every_pace() {
    let r = test_rules();
    for (pace, creature) in of_each_pace(r) {
        let ran = Chase::new(creature, 10).run_for_it(40.).unwrap_or_else(|| panic!("{creature} never lets go"));
        println!("{pace:<9} {creature:<20} {:>4.0} m run {:>4.0} m chased {:>4.1} s  {:>3.0} % health", ran.player_m, ran.mob_m, ran.seconds, ran.cost * 100.);
        let gives_up = r.pace(pace).unwrap().gives_up_m;
        assert!((ran.mob_m - gives_up).abs() < 2.0, "{creature}: {ran:?}, not {gives_up} m");
        assert!(ran.cost < 0.35, "{creature}: {ran:?}");
    }
}

#[test]
fn a_pack_fetches_no_other_on_the_way_and_goes_home_past_who_stands_there() {
    let mut c = Chase::new("grey_wolf", 10);
    // Another pack beside the way, too far off it to notice anybody itself.
    let other = c.h.spawn_mob("grey_wolf", 10, [40., 0., 8.], 0., 1, 0).unwrap();
    c.h.fight.set_unhurt(c.h.player(c.who).unwrap().unit, true);
    let own = c.h.player(c.who).unwrap().unit;
    c.h.report_mob(c.mob, [39., 0., 0.], false);
    let m = c.h.mobs.get_mut(&c.mob).unwrap();
    (m.home, m.fight_from) = ([0.; 3], [0.; 3]);
    c.h.fight.aggro(c.mob, own);
    c.h.mobs.get_mut(&c.mob).unwrap().hurt_at = 0.;
    c.h.pull_along(vec![]);
    assert!(!c.h.fight.unit(other).engaged(), "fetched on the way");
    // The same two at the place where the fight begins do help each other.
    c.h.mobs.get_mut(&c.mob).unwrap().fight_from = [39., 0., 0.];
    c.h.pull_along(vec![]);
    assert!(c.h.fight.unit(other).engaged(), "kin beside the fight joins in");

    // On its way home it passes somebody who only stands there.
    let mut c = Chase::new("grey_wolf", 10);
    c.h.report_mob(c.mob, [30., 0., 0.], false);
    c.h.mobs.get_mut(&c.mob).unwrap().returning = true;
    c.h.put_player(c.who, [15., 0., 1.], 0.);
    while c.h.mob(c.mob).unwrap().returning {
        c.step(0., 0.);
        assert!(!c.after() || !c.h.mob(c.mob).unwrap().returning);
        assert!(c.h.time_s() < 30., "it never gets home");
    }
    assert!(c.h.mob(c.mob).unwrap().feet[0] < 2.);
}

/// A rider passes at 15 m, by groups as large as the land has them (a big cat
/// hunts alone, lions do not): a blow lands now and then, not from each.
#[test]
fn a_rider_passes_a_group_at_fifteen_metres() {
    let groups = [("grey_wolf", 3), ("crownlands_puma", 1), ("steppe_lioness", 4), ("cliff_bandit_bowman", 3), ("restless_bones", 3)];
    for (creature, many) in groups {
        let mut c = Chase::new(creature, 15);
        for i in 1..many {
            c.h.spawn_mob(creature, 15, [-3. * i as f32, 0., 0.], 0., 0, i).unwrap();
        }
        c.h.put_player(c.who, [15., 0., -80.], 0.);
        let unit = c.h.player(c.who).unwrap().unit;
        let mut hits = 0;
        while c.feet()[2] < 80. {
            let hp = c.h.fight().unit(unit).hp();
            c.step(0., 10.);
            hits += usize::from(c.h.fight().unit(unit).hp() < hp);
        }
        println!("{creature}: {hits} hits on a rider at 15 m");
        assert!(hits <= 1, "{creature}: {hits} hits");
    }
}
