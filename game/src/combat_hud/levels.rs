//! The level announcement has its own visible time. The quiet reminder
//! beside experience survives it, including on rejoining with lessons due.

use crate::host::{interaction_distance, Host, Lore, TRADE_M};
use crate::intent::PlayerId;
use crate::view::{Banner, HudView, BANNER_S};
use solvane_base::flat;
use solvane_rules::inventory::coin_text;

#[derive(Default)]
pub struct LevelFeedback {
    banner: Option<Banner>,
    refresh_s: f32,
    pub(super) label: Option<&'static str>,
    pub(super) lines: Vec<String>,
}

impl LevelFeedback {
    /// Called alongside the level-up effect. Multiple levels in one award
    /// share a banner, with the individual unlocks kept in the log.
    pub fn gained(&mut self, level: u32, hp_gain: f32) {
        let mut title = format!("Level {level}");
        if hp_gain.round() > 0. {
            title.push_str(&format!("   +{hp_gain:.0} max health"));
        }
        self.banner = Some(Banner {
            title,
            subtitle: None,
            age_s: 0.,
        });
        self.refresh_s = 0.;
    }

    /// Called only when the HUD is visible and unobstructed. A place name
    /// never replaces the level during its five seconds.
    pub fn show(&mut self, host: &Host, who: PlayerId, walk: &mut HudView, key: &str, dt: f32) {
        let Some(p) = host.player(who) else { return };
        if p.dead_since.is_some() {
            self.label = None;
            self.lines.clear();
            self.refresh_s = 0.;
            return;
        }
        self.refresh_s -= dt;
        if self.refresh_s <= 0. {
            // A quote rebuilds the master's full catalogue. Bound that work
            // while following moving posts, purchases and standing changes.
            self.refresh_s = 0.25;
            self.lines.clear();
            self.label = None;
            let k = &p.kit;
            let free = crate::augment_ui::points_left(
                host.rules(),
                &k.class,
                k.level,
                &k.augments,
                "",
                &[],
            );
            let mut summary = Vec::new();
            if let Some(training) = training(host, who) {
                self.label = Some("Training");
                summary.push(training[0].clone());
                self.lines.extend(training);
            }
            let paths = host.mastery_choice(who);
            if paths.current.is_none() && paths.state == crate::host::MasteryState::Ready {
                self.label.get_or_insert("Mastery");
                let line = format!("Choose a mastery path ({key})");
                summary.push(line.clone());
                self.lines.push(line);
            }
            if free > 0 {
                self.label.get_or_insert("Augments");
                let points = if free == 1 { "point" } else { "points" };
                let line = format!("{free} augment {points} available ({key})");
                summary.push(line.clone());
                self.lines.push(line);
            }
            if let Some(b) = &mut self.banner {
                b.subtitle = (!summary.is_empty()).then(|| summary.join("   ·   "));
            }
        }
        if let Some(b) = &mut self.banner {
            walk.banner = Some(b.clone());
            b.age_s += dt;
            if b.age_s >= BANNER_S {
                self.banner = None;
            }
        }
    }
}

fn training(host: &Host, who: PlayerId) -> Option<Vec<String>> {
    let p = host.player(who)?;
    let Some(lead) = host.training_lead(who) else {
        // A post might not be loaded yet. Carried scrolls still work here.
        let k = &p.kit;
        let ability = k
            .untrained
            .iter()
            .filter_map(|id| host.rules().class_ability(&k.class, id).ok())
            .filter(|a| a.level <= k.level)
            .max_by_key(|a| a.level)?;
        if let Some(hint) = host.field_lesson_hint(&k.class, &ability.id) {
            return Some(vec![format!("{} · {hint}", ability.name)]);
        }
        if crate::view::carries_scroll(host, who, &ability.id) {
            return Some(vec![format!("Scribe {} from your bags", ability.name)]);
        }
        let (_, hall) = host.rules().hall_of(&k.class)?;
        return Some(vec![format!("{} · seek the {}", ability.name, hall.name)]);
    };
    let lesson = lead.lesson;
    if lesson.lore == Lore::InBags {
        return Some(vec![format!("Scribe {} from your bags", lesson.name)]);
    }
    let np = host.quests()?.person(&lead.master)?;
    let post = np
        .post
        .split_once(':')
        .map_or(np.post.as_str(), |(kind, _)| kind);
    let cost = coin_text(lesson.price);
    let price = if lesson.not_now.is_some() {
        format!("need {cost}")
    } else {
        cost
    };
    let mut lines = vec![
        format!("{} · {price} with {}", lesson.name, np.name),
        format!(
            "{} · {}",
            solvane_base::words::spaced(&post),
            directions(p.feet, lead.feet)
        ),
    ];
    if let Some(why) = lesson.not_now {
        lines.push(why);
    }
    Some(lines)
}

fn directions(from: [f32; 3], to: [f32; 3]) -> String {
    if interaction_distance(from, to) <= TRADE_M {
        return "within reach".into();
    }
    let [x, y, z] = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let mut parts = Vec::new();
    if x.hypot(z) > 0.5 {
        let bearing = crate::pockets::cardinal_name(flat::yaw_of([x, z]));
        parts.push(format!("{:.0} m {bearing}", x.hypot(z)));
    }
    if !solvane_rules::fight::same_floor(from, to) {
        let side = if y > 0. { "above" } else { "below" };
        parts.push(format!("{:.0} m {side}", y.abs()));
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_survives_arrival_and_leaves_a_live_reminder() {
        use crate::host::{Event, Kit, OpenGround, XpFrom};
        use crate::view::hud;
        
        let rules = solvane_rules::test_rules();
        let mut h = Host::new(rules, OpenGround, "Downs", vec![]);
        let me = h
            .join_as("Ava", Kit::new("paladin", "human", 10), [0.; 3], 0.)
            .unwrap();
        h.grant_xp(
            me,
            rules.xp_to_next(10) + rules.xp_to_next(11),
            XpFrom::Discovery {
                site: "Market".into(),
            },
        );
        let mut feedback = LevelFeedback::default();
        for e in h.take_events() {
            if let Event::LevelUp { level, hp_gain, .. } = e.event {
                feedback.gained(level, hp_gain);
            }
        }
        let arrival = Banner {
            title: "Market".into(),
            subtitle: None,
            age_s: 1.,
        };
        let mut walk = hud(&h, me).unwrap();
        for _ in 0..5 {
            walk.banner = Some(arrival.clone());
            feedback.show(&h, me, &mut walk, "F8", 1.);
            let b = walk.banner.as_ref().unwrap();
            assert!(b.title.starts_with("Level 12") && b.title.contains("max health"));
            assert!(b.subtitle.as_ref().unwrap().contains("F8"));
        }
        walk.banner = Some(arrival.clone());
        feedback.show(&h, me, &mut walk, "F8", 1.);
        assert_eq!(walk.banner, Some(arrival));
        assert_eq!(feedback.label, Some("Training"));
        h.player_mut_for_test(me).kit.untrained.clear();
        feedback.show(&h, me, &mut walk, "F9", 1.);
        assert_eq!(feedback.label, Some("Augments"));
        assert!(feedback.lines[0].contains("F9"));
    }

    #[test]
    fn mastery_reminder_uses_the_bound_key_until_a_path_is_chosen() {
        use crate::host::{Kit, OpenGround};
        use crate::intent::Intent;
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Downs", vec![]);
        let me = h.join_as("Ava", Kit::new("wizard", "human", 20), [0.; 3], 0.).unwrap();
        let mut feedback = LevelFeedback::default();
        let mut walk = crate::view::hud(&h, me).unwrap();
        feedback.show(&h, me, &mut walk, "F8", 1.);
        assert_eq!(feedback.label, Some("Mastery"));
        assert!(feedback.lines[0].contains("F8"));
        h.apply_intent(me, Intent::Mastery("frost_binder".into()));
        feedback.show(&h, me, &mut walk, "F8", 1.);
        assert!(!feedback.lines.iter().any(|s| s.contains("mastery")));
    }

    #[test]
    fn directions_respect_floor_and_compass() {
        assert_eq!(directions([0.; 3], [0., 4., 0.]), "4 m above");
        assert_eq!(
            directions([0.; 3], [0., -3., -15.]),
            "15 m north, 3 m below"
        );
        assert_eq!(directions([0.; 3], [1., 0., 0.]), "within reach");
    }
}
