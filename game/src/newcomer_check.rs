//! `SOLVANE_DEMO=newcomer`: the first minutes of a new player, with a
//! picture of every moment that has to explain itself. The front end makes a
//! character (`SOLVANE_FRONT_PEOPLE`, `SOLVANE_FRONT_CLASS`) and enters the
//! world as a person would: the ability tour, the Field Guide, the quest
//! signs and the tracker all run, which the other demos leave out. The
//! script answers through intents alone, but is put down near each contact
//! instead of walking there, so it says what a newcomer sees and not how
//! long the way is (that is `examples/first_hour.rs`).
//!
//! Pictures go to `SOLVANE_NEWCOMER_OUT` (default `newcomer`). Run it
//! without `verify.py` in the cloud (real time), with a scratch
//! `SOLVANE_SAVES`; it closes the game when it is done:
//!
//! ```text
//! SOLVANE_DEMO=newcomer SOLVANE_FRONT_CLASS=warrior SOLVANE_FRONT_PEOPLE=human target/release/solvane
//! ```

use crate::ability_dialog::AbilityDialog;
use crate::field_guide::BADGE_QUEST;
use crate::host::Host;
use crate::intent::{Intent, PlayerId};
use crate::quest_ui::QuestUi;
use crate::townsfolk::{Folk, TALK_FRONT_M};
use engine::prelude::*;
use solvane_base::flat;
use solvane_rules::UnitId;
use std::collections::VecDeque;
use std::path::PathBuf;

const RISSA: &str = "rissa_brass";
const BORO: &str = "boro_rivet";
const CRAB_QUEST: &str = "teeth_of_the_comb";
const PREY: &str = "shore_crab";
/// A stage that has not finished by then is given up, so a run always ends.
const GIVE_UP_S: f32 = 240.0;

/// True for `SOLVANE_DEMO=newcomer`.
pub fn wanted() -> bool {
    engine::env::text("SOLVANE_DEMO").as_deref() == Some("newcomer")
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    /// Every starting ability's dialog, one after another.
    Tour,
    /// A picture under this name once this many seconds have passed.
    Look(&'static str, f32),
    Wait(f32),
    /// Run ahead for this long.
    Run(f32),
    /// Before a person, once they stand there.
    Meet(&'static str),
    /// Speak to them, with these quests handed in.
    Talk(&'static str, bool),
    Offer,
    Accept(&'static str),
    CloseTalk,
    /// Near the closest shore crab, turned to it.
    Hunt,
    Fight,
    Loot,
    Fall,
    Done,
}

const SCRIPT: &[Stage] = {
    use Stage::*;
    &[
        Tour,
        Look("arrival", 3.0),
        Run(2.0),
        Look("walking", 0.5),
        Meet(RISSA),
        Look("rissa", 2.0),
        Talk(RISSA, false),
        Look("rissa-talk", 3.0),
        Offer,
        Look("rissa-offer", 3.0),
        Accept(BADGE_QUEST),
        Look("rissa-accepted", 1.0),
        CloseTalk,
        Look("job-taken", 2.0),
        Meet(BORO),
        Look("boro", 2.0),
        Talk(BORO, false),
        Look("boro-talk", 3.0),
        Offer,
        Accept(CRAB_QUEST),
        Look("boro-accepted", 2.0),
        CloseTalk,
        Look("after-boro", 2.0),
        Hunt,
        Look("crab", 2.0),
        Fight,
        Look("spoils", 2.0),
        Loot,
        Look("looted", 2.0),
        Meet(RISSA),
        Talk(RISSA, false),
        Look("reward", 3.0),
        Talk(RISSA, true),
        Look("paid", 2.0),
        CloseTalk,
        Look("after-reward", 2.0),
        Fall,
        Look("fallen", 3.0),
        // The last picture is written a few frames after it is asked for.
        Wait(10.0),
        Done,
    ]
};

pub struct NewcomerCheck {
    out: PathBuf,
    at: usize,
    since: Option<f32>,
    /// The ability whose dialog has its picture, and when it opened.
    shown: Option<(String, f32, bool)>,
    asked: bool,
    placed: bool,
    shots: u32,
    used_at: f32,
    prey: Option<UnitId>,
    given_up: Vec<String>,
    events: VecDeque<PathBuf>,
}

impl NewcomerCheck {
    pub fn from_setting() -> Option<Self> {
        wanted().then(|| NewcomerCheck {
            out: engine::env::path("SOLVANE_NEWCOMER_OUT").unwrap_or_else(|| "newcomer".into()),
            at: 0,
            since: None,
            shown: None,
            asked: false,
            placed: false,
            shots: 0,
            used_at: 0.0,
            prey: None,
            given_up: vec![],
            events: VecDeque::new(),
        })
    }

    /// The picture to take now, if one is due.
    pub fn picture(&mut self) -> Option<PathBuf> {
        self.events.pop_front()
    }

    fn shoot(&mut self, name: &str) {
        self.shots += 1;
        self.events
            .push_back(self.out.join(format!("{:02}-{name}.png", self.shots)));
    }

    fn next(&mut self) {
        self.at += 1;
        self.since = None;
        self.asked = false;
        self.placed = false;
    }

    pub fn done(&self) -> bool {
        SCRIPT[self.at] == Stage::Done && self.events.is_empty()
    }

    pub fn step(
        &mut self,
        host: &mut Host,
        who: PlayerId,
        folk: &Folk,
        quests: &mut QuestUi,
        tour: &mut AbilityDialog,
        now: f32,
    ) -> Vec<Intent> {
        let mut out = vec![];
        if host.player(who).is_none() {
            return out;
        }
        let since = now - *self.since.get_or_insert(now);
        let stage = SCRIPT[self.at];
        if since > GIVE_UP_S && !matches!(stage, Stage::Done | Stage::Tour) {
            crate::glog!("solvane: newcomer gives up on {stage:?}");
            self.given_up.push(format!("{stage:?}"));
            out.push(Intent::Move {
                forward: 0.0,
                right: 0.0,
            });
            self.next();
            return out;
        }
        match stage {
            Stage::Tour => self.tour(tour, now, since),
            Stage::Look(name, after) => {
                if since >= after {
                    self.shoot(name);
                    self.next();
                }
            }
            Stage::Wait(seconds) => {
                if since >= seconds {
                    self.next();
                }
            }
            Stage::Run(seconds) => {
                let over = since >= seconds;
                if over || !self.asked {
                    self.asked = true;
                    out.push(Intent::Move {
                        forward: if over { 0.0 } else { 1.0 },
                        right: 0.0,
                    });
                }
                if over {
                    self.next();
                }
            }
            Stage::Meet(person) => self.meet(host, who, folk, person),
            Stage::Talk(person, hand_in) => {
                if !self.asked {
                    self.asked = true;
                    out.push(if hand_in {
                        quests.claim_first(host, who, person, BADGE_QUEST)
                    } else {
                        Intent::converse(person, None)
                    });
                } else if quests.talking_to() == Some(person) {
                    self.next();
                }
            }
            Stage::Offer => {
                if !self.asked {
                    self.asked = true;
                    out.extend(quests.first_offer(host, who));
                } else if quests.offer().is_some() {
                    self.next();
                }
            }
            Stage::Accept(quest) => {
                out.push(Intent::AcceptQuest(quest.into()));
                self.next();
            }
            Stage::CloseTalk => {
                quests.close_talk();
                self.next();
            }
            Stage::Hunt => self.hunt(host, who, &mut out),
            Stage::Fight => self.fight(host, who, now, &mut out),
            Stage::Loot => {
                if let Some(corpse) = self.prey {
                    out.push(Intent::Loot {
                        corpse: corpse as u32,
                        index: None,
                    });
                }
                self.next();
            }
            Stage::Fall => {
                out.push(Intent::Cheat(crate::intent::Cheat::Die));
                self.next();
            }
            Stage::Done => {}
        }
        out
    }

    /// Each dialog gets a picture after three seconds, and "Next" after that.
    fn tour(&mut self, tour: &mut AbilityDialog, now: f32, since: f32) {
        let Some(id) = tour.showing().map(str::to_string) else {
            if since > 3.0 && !tour.is_open() {
                self.next();
            }
            return;
        };
        let (at, shot) = match self.shown.take() {
            Some((s, at, shot)) if s == id => (at, shot),
            _ => (now, false),
        };
        if shot && now > at + 3.5 {
            tour.close_current();
        } else {
            if !shot && now > at + 3.0 {
                self.shoot(&format!("tour-{id}"));
            }
            self.shown = Some((id, at, shot || now > at + 3.0));
        }
    }

    /// First beside the post (a person comes only when the player is near),
    /// then before the person's face.
    fn meet(&mut self, host: &mut Host, who: PlayerId, folk: &Folk, person: &str) {
        if let Some(g) = folk.givers().iter().find(|g| g.id == person) {
            let [sin, cos] = flat::toward(g.yaw_deg);
            let at = g.feet
                + Vec3::new(sin, 0.0, cos) * TALK_FRONT_M as f32
                + Vec3::new(cos, 0.0, -sin) * 0.9;
            host.put_player(who, at.to_array(), flat::yaw_of(g.feet - at));
            self.next();
        } else if !self.placed {
            if let Some(at) = host.quest_person(person) {
                self.placed = true;
                host.put_player(who, [at[0] + 2.0, at[1], at[2]], -90.0);
            }
        }
    }

    fn hunt(&mut self, host: &mut Host, who: PlayerId, out: &mut Vec<Intent>) {
        let Some(me) = host.player(who).map(|p| p.feet) else {
            return;
        };
        let near = host
            .mobs()
            .filter(|m| m.creature == PREY && m.dead_since.is_none())
            .min_by(|a, b| flat::dist(a.feet, me).total_cmp(&flat::dist(b.feet, me)))
            .map(|m| (m.unit, m.feet));
        if let Some((unit, at)) = near.filter(|_| self.placed) {
            let from = [at[0], at[1] + 0.3, at[2] - 9.0];
            host.put_player(who, from, flat::yaw_to(from, at));
            self.prey = Some(unit);
            out.push(Intent::Target(Some(unit as u32)));
            self.next();
        } else if !self.placed {
            // The first of the starter crabs below the quays (encounters.json).
            self.placed = true;
            host.put_player(who, [-1370.0, 6.0, 3590.0], 0.0);
        }
    }

    /// Runs up, swings, and uses whatever is ready, first slot first.
    fn fight(&mut self, host: &Host, who: PlayerId, now: f32, out: &mut Vec<Intent>) {
        let (Some(p), Some(v)) = (host.player(who), crate::view::combat(host, who)) else {
            return;
        };
        let mob = self.prey.and_then(|u| host.mob(u));
        let Some(m) = mob.filter(|m| m.dead_since.is_none()) else {
            out.push(Intent::Move {
                forward: 0.0,
                right: 0.0,
            });
            self.next();
            return;
        };
        if now < self.used_at + 0.5 {
            return;
        }
        self.used_at = now;
        if !self.asked {
            self.asked = true;
            self.shoot("pulled");
        }
        out.push(Intent::Target(Some(m.unit as u32)));
        out.push(Intent::Face {
            yaw_deg: flat::yaw_to(p.feet, m.feet),
        });
        let far = flat::dist(p.feet, m.feet) > 2.2;
        out.push(Intent::Move {
            forward: if far { 1.0 } else { 0.0 },
            right: 0.0,
        });
        if !v.auto_attack {
            out.push(Intent::AutoAttack(true));
        }
        if v.cast.is_none() {
            if let Some(s) = v.slots.iter().find(|s| s.usable && s.cooldown_left <= 0.0) {
                out.push(Intent::UseAbility(s.ability.clone()));
            }
        }
    }

    pub fn check(&self, world: &mut World) {
        world.report("newcomer_stage", format!("{:?}", SCRIPT[self.at]));
        world.report("newcomer_pictures", self.shots);
        world.check(
            "every stage of the newcomer's way went through",
            self.given_up.is_empty(),
        );
    }
}
