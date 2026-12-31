//! Draw the current goal or contact after the other markers. Keep the person's post
//! and the distance readable even when the dial cannot separate neighbours.
use super::*;
use solvane_base::flat;

fn label(person: &MapPerson, me: [f32; 2]) -> String {
    let dx = person.at[0] - me[0];
    let dz = person.at[1] - me[1];
    let place = match (person.town, person.destination.unwrap_or_default().split(':').next()) {
        (Some(town), _) => format!("{town} · "),
        (None, Some("smithy")) => "Smithy · ".into(),
        (None, Some("market")) => "Market · ".into(),
        _ => String::new(),
    };
    let metres = dx.hypot(dz);
    if metres < 1. {
        return format!("{place}Here");
    }
    let direction = crate::pockets::cardinal_name(flat::yaw_of([dx, dz]));
    if metres >= 1000. {
        return format!("{place}{:.1} km {direction}", metres / 1000.);
    }
    format!("{place}{metres:.0} m {direction}")
}

fn on_dial(delta: Vec2, metres: f32) -> (Vec2, Option<f32>) {
    let offset = delta * (MINI_RADIUS / metres);
    // Keep a close destination just outside the character arrow. The
    // distance label always uses the real post, including within reach.
    if delta.length() >= 1. && offset.length() < 22. {
        (offset.normalized() * 22., None)
    } else if offset.length() <= MINI_RADIUS - 12. {
        (offset, None)
    } else {
        let angle = crate::attractions::screen_bearing([delta.x, delta.y]);
        (delta.normalized() * (MINI_RADIUS - 15.), Some(angle))
    }
}

/// What the maps point out: the followed quest's goal, else its contact.
struct Shown<'a> {
    at: [f32; 2],
    name: &'a str,
    line: String,
    person: Option<&'a MapPerson<'a>>,
}

impl<'a> Shown<'a> {
    fn of(v: &'a MapView, at: impl Fn(&MapGoal) -> [f32; 2]) -> Option<Self> {
        if let Some(goal) = &v.goal {
            return Some(Shown { at: at(goal), name: &goal.name, line: goal.how.clone(), person: None });
        }
        let m = v.people.iter().find(|m| m.destination.is_some())?;
        Some(Shown { at: m.at, name: m.name, line: label(m, v.me), person: Some(m) })
    }

    fn symbol(&self, ui: &SkinUi, p: Pos2) {
        match self.person {
            Some(m) => m.symbol(ui, p),
            None => ui.map_pin(p, MapPin::Quest, 1.),
        }
    }
}

fn pin(ui: &SkinUi, p: Pos2, me: Pos2, m: &Shown) {
    // At arm's length don't cover the player's heading arrow.
    if p.distance(me) >= 18. {
        ui.glass_panel(Rect::from_center_size(p, Vec2::splat(22.)), [11.; 4]);
        m.symbol(ui, p);
    }
}

pub(super) fn dial(
    ui: &SkinUi,
    v: &MapView,
    floor: Option<&Floor>,
    c: Pos2,
    metres: f32,
    plaque: Rect,
    tip: &mut Option<(Pos2, String)>,
) {
    let Some(m) = Shown::of(v, |g| g.spot).filter(|m| floor.is_none_or(|f| f.known(m.at))) else { return };
    let delta = vec2(m.at[0] - v.me[0], m.at[1] - v.me[1]);
    let (offset, pointer) = on_dial(delta, metres);
    if let Some(angle) = pointer {
        let at = c + delta.normalized() * (MINI_RADIUS + 8.);
        ui.map_pin(at, MapPin::Pointer(angle), 1.);
    }
    let p = c + offset;
    pin(ui, p, c, &m);
    let width = (ui.text_width(m.name, "tip") + 26.).max(ui.text_width(&m.line, "small"));
    let panel = location_plaque(pos2(c.x, plaque.bottom() + 26.), ui.size().x, width);
    ui.glass_panel(panel, [6.; 4]);
    let at = panel.center() - vec2(0., 9.);
    m.symbol(ui, at - vec2(ui.text_width(m.name, "tip") * 0.5 + 6., 0.));
    ui.label(at + vec2(11., 0.), Align2::CENTER_CENTER, m.name, "tip");
    ui.label(
        panel.center() + vec2(0., 10.),
        Align2::CENTER_CENTER,
        &m.line,
        "small",
    );
    if ui
        .pointer()
        .is_some_and(|h| h.distance(p) < 12. || panel.contains(h))
    {
        *tip = Some((panel.left_center(), m.name.to_owned()));
    }
}

pub(super) fn page(
    ui: &SkinUi,
    v: &MapView,
    vp: Rect,
    to_ui: &dyn Fn([f32; 2]) -> Pos2,
    tip: &mut Option<(Pos2, String)>,
) {
    let Some(m) = Shown::of(v, |g| g.mark) else { return };
    let p = to_ui(m.at);
    if !vp.shrink(2.).contains(p) {
        return;
    }
    let me = to_ui(v.me);
    pin(ui, p, me, &m);
    let text = format!("{} · {}", m.name, m.line);
    let width = ui.text_width(&text, "small") + 40.;
    let y = if p.y < vp.top() + 45. || (me.y < p.y && p.y - me.y < 48. && p.y < vp.bottom() - 45.) {
        p.y + 29.
    } else {
        p.y - 29.
    };
    let half = (width / 2.).min(vp.width() / 2.);
    let x = p.x.clamp(vp.left() + half, vp.right() - half);
    let panel = Rect::from_center_size(pos2(x, y), vec2(width, 26.));
    ui.glass_panel(panel, [6.; 4]);
    m.symbol(ui, panel.left_center() + vec2(14., 0.));
    ui.label(
        panel.center() + vec2(10., 0.),
        Align2::CENTER_CENTER,
        &text,
        "small",
    );
    if ui
        .pointer()
        .is_some_and(|h| h.distance(p) < 12. || panel.contains(h))
    {
        *tip = Some((p, m.name.to_owned()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{field_guide::BADGE_QUEST, host::Kit};
    

    #[test]
    fn boro_has_priority_over_mili_and_points_back_to_rissa() {
        let root = solvane_base::repo::data();
        let rules = solvane_rules::test_rules();
        let book = QuestBook::load(root.join("world/veridia/quests.json"), &rules).unwrap();
        let mut kit = Kit::new("warrior", "human", 1);
        let market = [-1503.7, 3474.6];
        let smithy = [-1660.4, 3502.7];
        let contact = |kit: &Kit| book.current_contact(&kit.quests, BADGE_QUEST);
        assert!(contact(&kit).is_none());
        kit.quests
            .active
            .insert(BADGE_QUEST.into(), Default::default());
        assert!(book.quest_pin(&kit.quests, kit.quest_access(1), "boro_rivet"));
        let target = contact(&kit);
        assert_eq!(target, Some("boro_rivet"));
        let people = [
            MapPerson::live(&rules, &book, "boro_rivet", smithy, None, &kit, 1, target, false).unwrap(),
            MapPerson::live(
                &rules,
                &book,
                "mili_tongs",
                [-1658.65, 3502.35],
                None,
                &kit,
                1,
                target,
                false,
            )
            .unwrap(),
        ];
        assert_eq!(sorted_people(&people)[0].name, "Mili Tongs");
        let m = people.iter().find(|m| m.destination.is_some()).unwrap();
        assert_eq!(m.name, "Boro Rivet");
        assert_eq!(m.sign, Some(QuestMark::Talk));
        assert_eq!(label(m, market), "Smithy · 159 m west");
        let delta = vec2(smithy[0] - market[0], smithy[1] - market[1]);
        let (p, arrow) = on_dial(delta, MINI_RADII_M[0]);
        assert!(p.x < 0. && p.y > 0. && p.length() < MINI_RADIUS);
        assert!((-110. ..-90.).contains(&arrow.unwrap()));
        assert!(on_dial(delta, MINI_RADII_M[1]).1.is_none());
        let (close, rim) = on_dial(vec2(-2., 0.), MINI_RADII_M[0]);
        assert!(close.x < -18. && rim.is_none());
        kit.quests.active.get_mut(BADGE_QUEST).unwrap().step = 1;
        assert_eq!(contact(&kit), Some("rissa_brass"));
        let hand_in = MapPerson::live(rules, &book, "rissa_brass", market, None, &kit, 1, contact(&kit), false).unwrap();
        assert_eq!(hand_in.sign, Some(QuestMark::Return));
        kit.quests.active.clear();
        assert!(contact(&kit).is_none());
    }

    #[test]
    fn a_contact_in_another_town_is_pointed_to_by_the_map() {
        let rules = solvane_rules::test_rules();
        let book = QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), rules).unwrap();
        let mut kit = Kit::new("warrior", "human", 5);
        kit.quests.done.insert("the_drawer_that_hums".into());
        let home = crate::host::QuestHome {
            person: "darra_coil".into(),
            place: "Valenport Way-Spire".into(),
            at: [-2362., -229.],
            radius: 25.,
        };
        let pin = MapPerson::afar(rules, &book, &home, &kit, 1).unwrap();
        assert_eq!(pin.sign, Some(QuestMark::Locked));
        assert_eq!(label(&pin, [-2362., 3771.]), "Valenport Way-Spire · 4.0 km north");
        kit.level = 8;
        assert_eq!(MapPerson::afar(rules, &book, &home, &kit, 1).unwrap().sign, Some(QuestMark::Offer(9)));
    }

    #[test]
    fn work_far_below_the_player_lies_under_the_rest_and_says_its_level() {
        let rules = solvane_rules::test_rules();
        let book = QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), rules).unwrap();
        let mut kit = Kit::new("warrior", "human", 1);
        let pin = |kit: &Kit| MapPerson::live(rules, &book, "rissa_brass", [0.; 2], None, kit, 1, None, false).unwrap();
        let near = pin(&kit);
        assert_eq!((near.con, person_tip(&near).as_str()), (Con::White, "Rissa Brass (quest, level 1)"));
        kit.level = 9;
        let old = pin(&kit);
        assert_eq!((old.sign, old.con), (Some(QuestMark::Offer(1)), Con::Grey));
        assert_eq!(sorted_people(&[near, old])[0].con, Con::Grey);
    }
}
