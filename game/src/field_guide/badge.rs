//! An optional lead, never an accepted or tracked quest. Read the local
//! player's log and the same placed posts and Talk target as conversation.
use crate::host::{interaction_distance, Host, TALK_M};
use crate::intent::PlayerId;
use crate::key_caps::cap;
use crate::options::{Action, Keys};
use solvane_base::flat;
use solvane_rules::quests::QuestBook;

pub(crate) const QUEST: &str = "one_badge_two_owners";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Visit {
    Offer,
    Inspector,
    Reward,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Approach {
    Walk(u32, &'static str),
    Click,
    Talk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadgeLead {
    visit: Visit,
    approach: Approach,
    /// Which way to turn, in whole degrees (0 ahead, clockwise), while there is a way to go.
    bearing: Option<i16>,
}

impl BadgeLead {
    pub fn sample(
        host: &Host,
        book: &QuestBook,
        who: PlayerId,
        yaw: f32,
        near: Option<&str>,
    ) -> Option<Self> {
        let p = host.player(who)?;
        let log = &p.kit.quests;
        let active = log.active.get(QUEST);
        if active.is_none() && (p.kit.level != 1 || !log.done.is_empty() || !log.active.is_empty())
        {
            return None;
        }
        let q = book.quest(QUEST)?;
        let (visit, person) = match active {
            None => {
                book.can_take(log, QUEST, p.kit.quest_access(host.trade_day()))
                    .ok()?;
                (Visit::Offer, q.giver.as_str())
            }
            Some(a) => {
                let visit = if a.ready(q) {
                    Visit::Reward
                } else {
                    Visit::Inspector
                };
                (visit, book.current_contact(log, QUEST)?)
            }
        };
        let to = host.quest_person(person)?;
        let approach = approach(p.feet, yaw, to, near == Some(person))?;
        let bearing = matches!(approach, Approach::Walk(..))
            .then(|| crate::view::toward_deg(p.feet, yaw, to))
            .flatten()
            .map(|deg| deg.round() as i16);
        Some(Self {
            visit,
            approach,
            bearing,
        })
    }

    /// Which way the card's arrow points (degrees clockwise from ahead).
    pub(super) fn bearing(self) -> Option<f32> {
        self.bearing.map(f32::from)
    }

    pub fn copy(self, keys: &Keys) -> (&'static str, [String; 2]) {
        let (title, name, place, action) = match self.visit {
            Visit::Offer => (
                "First job · Rissa Brass",
                "Rissa Brass",
                "Market scales",
                "Pick “One Badge, Two Owners”, then Take it.",
            ),
            Visit::Inspector => (
                "Find Boro Rivet",
                "Boro Rivet",
                "Smithy",
                "Boro checks your badge when you talk.",
            ),
            Visit::Reward => (
                "Return to Rissa Brass",
                "Rissa Brass",
                "Market scales",
                "Pick a reward, then choose “Hand in”.",
            ),
        };
        let lines = match self.approach {
            Approach::Walk(m, "behind you") => [
                format!("{place} · {m} m behind you"),
                format!(
                    "Hold {} or {} to turn around first.",
                    cap(keys.get(Action::TurnLeft)),
                    cap(keys.get(Action::TurnRight))
                ),
            ],
            Approach::Walk(m, direction) => [
                format!("{place} · {m} m {direction}"),
                format!(
                    "Hold {} to move. Right-drag to steer.",
                    cap(keys.get(Action::Forward))
                ),
            ],
            Approach::Click => [format!("Click {name} to talk."), action.into()],
            Approach::Talk => [
                format!("Press {} to talk to {name}.", cap(keys.get(Action::Talk))),
                action.into(),
            ],
        };
        (title, lines)
    }
}

fn approach(from: [f32; 3], yaw: f32, to: [f32; 3], selected: bool) -> Option<Approach> {
    let m = flat::dist(from, to);
    // Stay local to the quays, including the 159 m crossing to the smithy.
    if m > 200. || (from[1] - to[1]).abs() > 20. {
        return None;
    }
    let distance = interaction_distance(from, to);
    if m <= TALK_M && !distance.is_finite() {
        return None;
    }
    if distance <= TALK_M {
        return Some(if selected {
            Approach::Talk
        } else {
            Approach::Click
        });
    }
    let deg = crate::view::toward_deg(from, yaw, to)?;
    let direction = match (deg.abs(), deg < 0.) {
        (a, _) if a < 8. => "straight ahead",
        (a, true) if a < 30. => "slightly left",
        (a, false) if a < 30. => "slightly right",
        (a, true) if a < 70. => "ahead left",
        (a, false) if a < 70. => "ahead right",
        (a, _) if a > 145. => "behind you",
        (_, true) => "to your left",
        (_, false) => "to your right",
    };
    Some(Approach::Walk(m.round() as u32, direction))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field_guide::{Context, FieldGuide, Lesson};
    use crate::options::Controls;
    use solvane_rules::save::GuideProgress;

    #[test]
    fn arrival_waits_for_the_tour_and_stays_until_dismissed() {
        let mut guide = FieldGuide::default();
        let mut progress = GuideProgress::default();
        let mut c = Context {
            badge: Some(BadgeLead {
                visit: Visit::Offer,
                approach: Approach::Walk(22, "slightly left"),
                bearing: Some(-16),
            }),
            level: 1,
            blocked: true,
            ..Default::default()
        };
        for _ in 0..180 {
            guide.advance(&mut progress, &c, 0.1, false);
        }
        assert_eq!(guide.showing, None);
        c.blocked = false;
        guide.advance(&mut progress, &c, 0.1, false);
        assert_eq!(guide.showing, Some(Lesson::Badge));
        c.moving = true;
        c.vendor = true;
        for _ in 0..300 {
            guide.advance(&mut progress, &c, 0.1, false);
        }
        assert_eq!(guide.showing, Some(Lesson::Badge));
        c.fighting = true;
        guide.advance(&mut progress, &c, 0.1, false);
        assert_eq!(guide.showing, None);
        c.fighting = false;
        guide.advance(&mut progress, &c, 0.1, false);
        assert_eq!(guide.showing, Some(Lesson::Badge));
        guide.retire(&mut progress, true);
        let mut reload = FieldGuide::default();
        reload.advance(&mut progress, &c, 0.1, false);
        assert_ne!(reload.showing, Some(Lesson::Badge));
        assert!(!progress.done(Lesson::Badge.id()));
        progress.reset();
        c.tips_off = true;
        reload.advance(&mut progress, &c, 0.1, false);
        assert_eq!(reload.showing, None);
    }

    #[test]
    fn only_a_local_hand_in_demonstrates_the_job() {
        use crate::host::Event;
        use solvane_rules::quests::News;
        let mut guide = FieldGuide::default();
        let mut progress = GuideProgress::default();
        let me = PlayerId(1);
        let id = Lesson::Badge.id();
        let paid = |who| Event::Quest {
            who,
            news: News::Completed {
                quest: QUEST.into(),
                reward: Default::default(),
            },
        };
        guide.event(&mut progress, &paid(PlayerId(2)), me, 0, |_| false);
        assert!(!progress.quiet(id));
        let drop = Event::Quest {
            who: me,
            news: News::Abandoned {
                quest: QUEST.into(),
            },
        };
        guide.event(&mut progress, &drop, me, 0, |_| false);
        assert!(progress.quiet(id) && !progress.done(id));
        guide.event(&mut progress, &paid(me), me, 0, |_| false);
        assert!(progress.done(id));
    }

    #[test]
    fn directions_follow_the_view_and_use_the_correct_talk_target() {
        use Approach::*;
        let me = [0.; 3];
        let to = [0., 0., 22.];
        assert_eq!(
            approach(me, 0., to, false),
            Some(Walk(22, "straight ahead"))
        );
        assert_eq!(
            approach(me, -16., to, false),
            Some(Walk(22, "slightly left"))
        );
        assert_eq!(
            approach(me, 90., to, false),
            Some(Walk(22, "to your right"))
        );
        assert_eq!(approach(me, 179., to, false), Some(Walk(22, "behind you")));
        assert_eq!(approach(me, 0., [0., 0., 400.], false), None);
        assert_eq!(approach(me, 0., [0., 4., 1.], false), None);
        assert_eq!(approach(me, 0., [0., 0., 3.], false), Some(Click));
        assert_eq!(approach(me, 0., [0., 0., 3.], true), Some(Talk));
    }

    #[test]
    fn every_stop_fits_and_follows_rebound_keys() {
        let mut controls = Controls::default();
        controls.bind(Action::Talk, controls.keys().get(Action::Forward));
        let keys = controls.keys();
        for visit in [Visit::Offer, Visit::Inspector, Visit::Reward] {
            for approach in [
                Approach::Walk(159, "straight ahead"),
                Approach::Walk(22, "behind you"),
                Approach::Click,
                Approach::Talk,
            ] {
                let (title, lines) = BadgeLead {
                    visit,
                    approach,
                    bearing: None,
                }
                .copy(&keys);
                assert!(title.chars().count() <= 24);
                assert!(lines.iter().all(|l| l.chars().count() <= 44));
                match approach {
                    Approach::Walk(_, "behind you") => {
                        assert!(lines[1].contains("turn around first"))
                    }
                    Approach::Walk(..) => assert!(lines[1].contains("Hold [F]")),
                    Approach::Click => assert!(lines[0].starts_with("Click ")),
                    Approach::Talk => assert!(lines[0].starts_with("Press [W]")),
                }
            }
        }
    }
}
