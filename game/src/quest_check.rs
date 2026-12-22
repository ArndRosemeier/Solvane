//! `SOLVANE_DEMO=quests`: the quest pass of a verify run. Once a named
//! person stands in a drawn town, the player is put in front of them, hails
//! them, takes the quest they offer and opens the journal; the checks say
//! whether each step happened. `SOLVANE_QUEST_GIVER=<person id>` picks the
//! person (default: the first who comes).
//!
//! ```text
//! SOLVANE_DEMO=quests SOLVANE_START=millwrights_crossing SOLVANE_QUEST_GIVER=maren_holt python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 1800 --shots 1300,1500
//! ```

use crate::host::Host;
use crate::intent::{Intent, PlayerId};
use crate::quest_ui::QuestUi;
use crate::townsfolk::{Folk, TALK_FRONT_M};
use engine::prelude::*;
use solvane_base::flat;

/// Seconds the talk page stays up before the quest is taken (for the shot).
const TALK_S: f32 = 6.0;
/// Seconds the journal stays open.
const JOURNAL_S: f32 = 6.0;
/// The person has this long to come (their people's looks dress on a thread).
const COME_S: f32 = 150.0;

#[derive(Default)]
pub struct QuestCheck {
    step: u8,
    at: f32,
    giver: Option<String>,
    offer: Option<String>,
    /// The keyword asked about.
    asked: Option<String>,
    pub talked: bool,
    pub taken: Option<String>,
}

impl QuestCheck {
    pub fn step(
        &mut self,
        host: &mut Host,
        who: PlayerId,
        folk: &Folk,
        ui: &mut QuestUi,
        now: f32,
    ) -> Vec<Intent> {
        let mut out = vec![];
        match self.step {
            0 => {
                let want = std::env::var("SOLVANE_QUEST_GIVER").ok();
                let g = (folk.givers().iter()).find(|g| want.as_ref().is_none_or(|w| *w == g.id));
                if let Some(g) = g {
                    // In front of them, a little to the side (so the camera
                    // behind the player sees them), facing them.
                    let y = g.yaw_deg.to_radians();
                    let (ahead, side) = (
                        Vec3::new(y.sin(), 0.0, y.cos()),
                        Vec3::new(y.cos(), 0.0, -y.sin()),
                    );
                    let at = g.feet + ahead * TALK_FRONT_M as f32 + side * 0.9;
                    let to = g.feet - at;
                    host.put_player(who, at.to_array(), flat::yaw_of(to));
                    self.giver = Some(g.id.clone());
                    crate::glog!("solvane: quest demo stands before {}", g.name);
                    (self.step, self.at) = (1, now);
                }
            }
            // A moment to settle (the camera follows), then hail.
            1 if now > self.at + 2.0 => {
                out.push(Intent::Hail {
                    person: self.giver.clone().expect("set in step 0"),
                });
                (self.step, self.at) = (2, now);
            }
            2 => {
                if ui.talking_to() == self.giver.as_deref() {
                    self.talked = true;
                    self.offer = ui.offer().map(str::to_string);
                    match (&self.offer, self.asked.clone(), ui.keywords().first()) {
                        // Work comes up when asked about: ask about the first keyword.
                        (None, None, Some(k)) if now > self.at + TALK_S * 0.5 => {
                            self.asked = Some(k.clone());
                            out.push(Intent::Ask {
                                person: self.giver.clone().expect("set in step 0"),
                                keyword: k.clone(),
                            });
                            self.at = now;
                        }
                        (Some(q), _, _) if now > self.at + TALK_S => {
                            out.push(Intent::AcceptQuest(q.clone()));
                            ui.close_talk();
                            (self.step, self.at) = (3, now);
                        }
                        _ => {}
                    }
                }
            }
            3 => {
                let log = host
                    .player(who)
                    .map(|p| p.kit.quests.clone())
                    .unwrap_or_default();
                if let Some(q) = self.offer.as_ref().filter(|q| log.active.contains_key(*q)) {
                    self.taken = Some(q.clone());
                    ui.journal = true;
                    (self.step, self.at) = (4, now);
                }
            }
            4 if now > self.at + JOURNAL_S => {
                ui.journal = false;
                (self.step, self.at) = (5, now);
            }
            _ => {}
        }
        out
    }

    /// The camera turned off the player's back while they talk, so the
    /// person shows beside the player (over the shoulder, as in the concept).
    pub fn cam_orbit(&self) -> Option<f32> {
        (1..=3).contains(&self.step).then_some(-24.0)
    }

    /// The verify checks (each only once its step has had time).
    pub fn check(&self, world: &mut World, now: f32) {
        world.check("a quest giver came to town", self.step > 0 || now < COME_S);
        world.check(
            "the quest giver answered",
            self.step != 2 || now < self.at + 10.0,
        );
        world.check(
            "the offered quest was taken",
            self.step != 3 || now < self.at + 5.0,
        );
        world.report("quest_demo_step", self.step);
        world.report("quest_giver", self.giver.clone().unwrap_or_default());
        world.report("quest_talked", self.talked);
        world.report("quest_asked", self.asked.clone().unwrap_or_default());
        world.report("quest_offered", self.offer.clone().unwrap_or_default());
        world.report("quest_taken", self.taken.clone().unwrap_or_default());
    }
}
