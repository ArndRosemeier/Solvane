//! `SOLVANE_DEMO=kill`: a pack at its kill and the birds over it, then a run that scares birds up
//! (host_prey.rs, host_birds.rs). Nothing attacks the player.
//!
//! ```text
//! SOLVANE_DEMO=kill SOLVANE_AT=<x>,<z> SOLVANE_HOUR=11 python <Engine>/tools/verify.py solvane_game \
//!   --manifest-path Cargo.toml --frames 1500 --shots 500,900,1400
//! ```
//!
//! Start 200 to 400 m from the home of a group whose habitat has `prey` (the census lists them,
//! docs/TESTING.md). `SOLVANE_LOOK_FAR=600` draws less land, for a machine without a graphics card. About one in five has a kill at a time: set `chance` to 1 in `data/ai.json`
//! (`prey.found`) for the run.

use crate::host::Host;
use crate::intent::{Cheat, Intent, PlayerId};
use engine::prelude::*;
use solvane_base::flat;
use solvane_rules::world_rules::LifeAct;

/// How long it looks from afar, and then from close by (s).
const FAR_S: f32 = 4.0;
const NEAR_S: f32 = 8.0;
/// From where it looks: at the birds, then at the kill (m).
const FAR_M: f32 = 150.0;
const NEAR_M: f32 = 14.0;
/// Then it runs this long (s): longer than the longest way without birds.
const RUN_S: f32 = 100.0;
/// No kill after this long: there is none (s).
const GIVE_UP_S: f32 = 30.0;

#[derive(Default)]
pub struct KillCheck {
    step: u8,
    since: f32,
    kill: Option<[f32; 3]>,
    /// The birds over it and the most who ate at once.
    birds: u8,
    ate: usize,
    rose: bool,
}

impl KillCheck {
    pub fn from_setting(demo: Option<&str>) -> Option<KillCheck> {
        (demo? == "kill").then(KillCheck::default)
    }

    /// Birds went up.
    pub fn birds_rose(&mut self) {
        self.rose = true;
    }

    pub fn step(&mut self, host: &mut Host, who: PlayerId, ground: &dyn Fn(f32, f32) -> f32, now: f32) -> Vec<Intent> {
        let go = |forward: f32| Intent::Move { forward, right: 0.0 };
        let on = now - self.since;
        match (self.step, self.kill) {
            (0, _) => {
                self.next(now);
                vec![Intent::Cheat(Cheat::AggroOff(true))]
            }
            (1, _) if on > GIVE_UP_S => {
                self.step = 5;
                vec![]
            }
            (1, _) => {
                let feet = host.player(who).map_or([0.0; 3], |p| p.feet);
                let kills = host.carrion().iter().filter(|c| c.remains.is_some());
                if let Some(c) = kills.min_by(|a, b| flat::dist(a.at, feet).total_cmp(&flat::dist(b.at, feet))).cloned() {
                    (self.kill, self.birds) = (Some(c.at), c.count);
                    stand(host, who, c.at, FAR_M, ground);
                    self.next(now);
                }
                vec![]
            }
            (2, Some(kill)) if on > FAR_S => {
                stand(host, who, kill, NEAR_M, ground);
                self.next(now);
                vec![]
            }
            (3, Some(kill)) => {
                let eats = |m: &&crate::host::Mob| m.act == LifeAct::Eat && flat::dist(m.feet, kill) < 6.0;
                self.ate = self.ate.max(host.mobs().filter(eats).count());
                if on < NEAR_S {
                    return vec![];
                }
                self.rose = false;
                self.next(now);
                vec![go(1.0)]
            }
            (4, _) if self.rose || on > RUN_S => {
                self.next(now);
                vec![go(0.0)]
            }
            _ => vec![],
        }
    }

    fn next(&mut self, now: f32) {
        self.step += 1;
        self.since = now;
    }

    pub fn check(&self, world: &mut World) {
        world.report("kill_step", self.step);
        world.report("kill_at", format!("{:?}", self.kill));
        world.report("kill_birds", self.birds);
        world.report("kill_ate", self.ate);
        if self.step >= 5 {
            world.check("a pack was found at its kill", self.kill.is_some());
            world.check("one of the pack ate", self.ate > 0);
            world.check("birds rose before a runner", self.rose);
        }
    }
}

/// Puts the player `m` metres from `at`, facing it.
fn stand(host: &mut Host, who: PlayerId, at: [f32; 3], m: f32, ground: &dyn Fn(f32, f32) -> f32) {
    let from = host.player(who).map_or(at, |p| p.feet);
    let [dx, dz] = flat::toward(flat::yaw_to(at, from));
    let (x, z) = (at[0] + dx * m, at[2] + dz * m);
    host.put_player(who, [x, ground(x, z), z], flat::yaw_to([x, z], [at[0], at[2]]));
}
