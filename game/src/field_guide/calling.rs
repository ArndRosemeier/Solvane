//! One short prompt per opening action. A result can precede its prompt, and
//! no prompt is evidence. Only world events reach this guide, never the dojo.
use super::*;
use crate::{host::Host, view::CombatView};
use solvane_rules::data::LessonOutcome;

#[derive(Default)]
pub struct Calling {
    active: Option<(&'static str, UnitId, f32)>,
}

pub struct Cue {
    pub socket: usize,
    pub description: &'static str,
    pub alpha: f32,
}

impl Calling {
    pub fn observe(book: &mut GuideProgress, host: &Host, who: PlayerId, event: &Event) {
        let Event::Fight(e) = event else { return };
        let Some(p) = host.player(who) else { return };
        let Ok(class) = host.rules().class(&p.kit.class) else {
            return;
        };
        for l in &class.first_lessons {
            if book.done(&l.ability) {
                continue;
            }
            if l.landed(p.unit, e) {
                book.complete(&l.ability);
            } else if let FightEvent::Used { unit, ability, .. }
            | FightEvent::CastStarted { unit, ability, .. } = e
            {
                if *unit == p.unit && *ability == l.ability {
                    book.try_action(ability);
                    if l.outcome == LessonOutcome::Summon
                        && matches!(e, FightEvent::Used { .. })
                        && host.fight().pet_of(p.unit).is_some()
                    {
                        book.complete(ability);
                    }
                }
            }
        }
    }

    pub fn pulse(
        &mut self,
        book: &mut GuideProgress,
        host: &Host,
        who: PlayerId,
        v: &CombatView,
        bar: &[Option<usize>],
        now: f32,
    ) -> Option<Cue> {
        let last = self.active.take();
        if v.level > 5 || v.dead || book.muted() {
            return None;
        }
        let p = host.player(who)?;
        let class = host.rules().class(&p.kit.class).ok()?;
        for l in &class.first_lessons {
            let id = l.ability.as_str();
            if book.done(id) || (book.quiet(id) && !last.is_some_and(|(a, _, _)| a == id)) {
                continue;
            }
            let Some((socket, recipient)) = bar.iter().enumerate().find_map(|(i, slot)| {
                let s = v.slots.get((*slot)?)?;
                (s.ability == id && !s.active).then_some((i, s.recipient?))
            }) else {
                continue;
            };
            if !host
                .fight()
                .opportunity(l, p.unit, recipient, p.speed_mps > 0.8)
            {
                continue;
            }
            let start = match last {
                Some((a, t, start)) if id == a && t == recipient => start,
                _ if book.quiet(id) => continue,
                _ => {
                    book.see(id);
                    book.retire(id, false);
                    now
                }
            };
            let left = 2.8 - (now - start);
            if left <= 0. {
                continue;
            }
            self.active = Some((id, recipient, start));
            return Some(Cue {
                socket,
                description: &l.description,
                alpha: (left * 1.8).min(1.),
            });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        host::{Kit, OpenGround},
        view,
    };
    use solvane_rules::{data::Resource, fight::Cause, Rules};
    use std::{path::Path, sync::OnceLock};

    fn fight(class: &str, range: f32) -> (Host, PlayerId, UnitId, UnitId) {
        static DATA: OnceLock<Rules> = OnceLock::new();
        let rules = DATA.get_or_init(|| {
            Rules::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        });
        let mut h = Host::new(rules, OpenGround, "Downs", vec![]);
        let who = h
            .join_as("Ava", Kit::new(class, "goblin", 1), [0.; 3], 0.)
            .unwrap();
        let me = h.player(who).unwrap().unit;
        let target = h
            .spawn_mob("redjaw_scout", 1, [0., 0., range], 0., 0, 0)
            .unwrap();
        h.fight_mut_for_test().set_target(me, target);
        (h, who, me, target)
    }

    fn show(
        h: &Host,
        who: PlayerId,
        lesson: &str,
        book: &mut GuideProgress,
        guide: &mut Calling,
    ) -> bool {
        let v = view::combat(h, who).unwrap();
        let i = v.slots.iter().position(|s| s.ability == lesson).unwrap();
        guide
            .pulse(book, h, who, &v, &[None, None, Some(i)], 0.)
            .is_some_and(|c| c.socket == 2)
    }

    #[test]
    fn every_calling_has_a_ready_opening_on_its_first_bar() {
        for (class, distance, engaged) in [
            ("warrior", 1., true),
            ("paladin", 1., true),
            ("shadowknight", 1., true),
            ("monk", 5., true),
            ("rogue", 6., false),
            ("bard", 2., true),
            ("shaman", 2., true),
            ("cleric", 15., true),
            ("druid", 12., true),
            ("wizard", 12., false),
            ("magician", 12., false),
            ("necromancer", 12., false),
            ("enchanter", 7., true),
            ("ranger", 3., true),
        ] {
            let (mut h, who, me, target) = fight(class, distance);
            if engaged {
                h.fight_mut_for_test().aggro(target, me);
            }
            let v = view::combat(&h, who).unwrap();
            let slots = &h.player(who).unwrap().kit.bars.slots[0];
            let bar: Vec<_> = slots
                .iter()
                .map(|id| {
                    id.as_ref()
                        .and_then(|id| v.slots.iter().position(|s| s.ability == *id))
                })
                .collect();
            let mut book = GuideProgress::default();
            let cue = Calling::default().pulse(&mut book, &h, who, &v, &bar, 0.);
            assert!(cue.is_some(), "{class} · {slots:?}");
        }
    }

    #[test]
    fn recovery_needs_both_a_wound_and_momentum() {
        let (mut h, who, me, _) = fight("warrior", 1.);
        let mut book = GuideProgress::default();
        let mut guide = Calling::default();
        let id = "second_wind";
        h.fight_mut_for_test().set_pool(me, Resource::Momentum, 3.);
        assert!(!show(&h, who, id, &mut book, &mut guide));
        h.fight_mut_for_test().set_pool(me, Resource::Momentum, 0.);
        let hp = h.fight().max_hp(me);
        h.fight_mut_for_test().harm(me, hp * 0.4, Cause::Swing);
        assert!(!show(&h, who, id, &mut book, &mut guide));
        h.fight_mut_for_test().set_pool(me, Resource::Momentum, 3.);
        assert!(show(&h, who, id, &mut book, &mut guide));
        assert!(book.lesson(id).seen && !book.done(id));
        let v = view::combat(&h, who).unwrap();
        assert!(guide.pulse(&mut book, &h, who, &v, &[None], 0.1).is_none());
        assert!(
            !show(&h, who, id, &mut book, &mut guide),
            "next opportunity is unaided"
        );
        for (actor, amount) in [(me + 1, 3.), (me, 0.), (me, 3.)] {
            Calling::observe(
                &mut book,
                &h,
                who,
                &Event::Fight(FightEvent::Healed {
                    user: actor,
                    target: me,
                    amount,
                    crit: false,
                    cause: Cause::Ability(id.into()),
                }),
            );
            assert_eq!(book.done(id), actor == me && amount > 0.);
        }
    }

    #[test]
    fn a_cast_cue_tracks_range_movement_and_readiness() {
        let (mut h, who, me, target) = fight("wizard", 45.);
        let mut book = GuideProgress::default();
        let mut guide = Calling::default();
        let id = "spark_lance";
        assert!(!show(&h, who, id, &mut book, &mut guide));
        h.fight_mut_for_test().set_pos(target, [0., 0., 15.]);
        h.player_mut_for_test(who).speed_mps = 4.;
        assert!(!show(&h, who, id, &mut book, &mut guide));
        h.player_mut_for_test(who).speed_mps = 0.;
        assert!(show(&h, who, id, &mut book, &mut guide));
        h.fight_mut_for_test().set_pool(me, Resource::Mana, 0.);
        assert!(!show(&h, who, id, &mut book, &mut guide));
    }

    #[test]
    fn sleep_needs_a_pair_and_credit_needs_the_local_landed_effect() {
        let (mut h, who, me, target) = fight("enchanter", 8.);
        let mut book = GuideProgress::default();
        let mut guide = Calling::default();
        let id = "mesmerize";
        h.fight_mut_for_test().aggro(target, me);
        assert!(!show(&h, who, id, &mut book, &mut guide));
        assert!(show(&h, who, "mirror_skin_rune", &mut book, &mut guide));
        let other = h
            .spawn_mob("redjaw_scout", 1, [0., 0., 7.], 0., 1, 0)
            .unwrap();
        h.fight_mut_for_test().aggro(other, me);
        assert!(show(&h, who, id, &mut book, &mut guide));
        let mut quiet = GuideProgress::default();
        quiet.set_muted(true);
        assert!(!show(&h, who, id, &mut quiet, &mut guide));
        Calling::observe(
            &mut quiet,
            &h,
            who,
            &Event::Fight(FightEvent::Used {
                unit: me,
                ability: id.into(),
                target,
                distance: 8.,
            }),
        );
        assert!(quiet.lesson(id).tried && !quiet.done(id));
        for from in [other, me] {
            Calling::observe(
                &mut quiet,
                &h,
                who,
                &Event::Fight(FightEvent::StatusOn {
                    unit: target,
                    from,
                    status: "mesmerized".into(),
                }),
            );
            assert_eq!(quiet.done(id), from == me);
        }
        assert!(!quiet.lesson(id).seen);
    }
}
