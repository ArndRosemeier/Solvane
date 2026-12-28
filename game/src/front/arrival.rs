//! Home, first arrival and standing are different questions. Read each
//! from the same data used by the world, before the player commits.
use super::*;
use crate::{
    embassies::watch_faction,
    townsfolk::FolkSpec,
    view::{guard_reaction, standing_score},
};
use engine::egui::Pos2;
use engine::ui_skin::{Tooltip, Window};
use solvane_areas::{destinations::Starts, world::WorldMap};
use solvane_rules::society::Guards;

struct City {
    name: String,
    faction: String,
    posted: bool,
    gate: bool,
}

pub(super) struct Arrival {
    cities: BTreeMap<String, City>,
    start: BTreeMap<String, String>,
    pub(super) open: bool,
}

impl Arrival {
    pub(super) fn load(root: &Path, rules: &Rules) -> Result<Self, String> {
        let data = root.join("../data");
        let starts = Starts::load(&data, WORLD).map_err(|e| e.to_string())?;
        let map = WorldMap::load(&data, "veridia").map_err(|e| e.to_string())?;
        let folk = FolkSpec::load(root)?;
        let gates: std::collections::BTreeSet<_> = solvane_areas::embassies::markers(&map)
            .filter(|s| s.hub)
            .map(|s| s.city)
            .collect();
        let mut cities = BTreeMap::new();
        for (town, capital) in &rules.factions.capitals {
            let place = map
                .places
                .iter()
                .find(|p| p.id == *town)
                .ok_or_else(|| format!("No place for the capital {town}"))?;
            let watch = watch_faction(rules, &folk, town);
            cities.insert(
                town.clone(),
                City {
                    name: place
                        .name
                        .split(" · ")
                        .next()
                        .unwrap_or(&place.name)
                        .to_owned(),
                    faction: watch.unwrap_or(capital).to_owned(),
                    posted: watch.is_some(),
                    gate: gates.contains(town.as_str()),
                },
            );
        }
        let mut start = BTreeMap::new();
        for id in rules.character.races.keys() {
            let place = starts
                .of(id)
                .map_err(|e| e.to_string())?
                .place
                .as_ref()
                .ok_or_else(|| format!("Missing arrival town for {id}"))?;
            if !cities.contains_key(place) {
                return Err(format!("Missing capital for arrival in {place}"));
            }
            start.insert(id.to_owned(), place.to_owned());
        }
        Ok(Self {
            cities,
            start,
            open: false,
        })
    }

    pub(super) fn town_name(&self, town: &str) -> Option<String> {
        self.cities.get(town).map(|city| city.name.clone())
    }

    fn home(&self, rules: &Rules, people: &str) -> String {
        rules.character.races[people]
            .homeland
            .iter()
            .map(|id| self.cities[id].name.as_str())
            .collect::<Vec<_>>()
            .join(" · ")
    }

    fn invitation(&self, rules: &Rules, people: &str) -> String {
        let homes = &rules.character.races[people].homeland;
        if homes.contains(&self.start[people]) {
            return "You’re on home ground. Find Rissa Brass by the scales and choose “One Badge, Two Owners”.".into();
        }
        let gates = homes
            .iter()
            .filter(|id| self.cities[*id].gate)
            .map(|id| self.cities[id].name.as_str())
            .collect::<Vec<_>>();
        if gates.is_empty() {
            return format!(
                "There’s no direct gate to {}. Ask Rissa Brass at the scales about passage.",
                self.home(rules, people)
            );
        }
        format!("To visit {}, take a free gate at the Circle of Nations northwest of the market. Return through the same gate.", gates.join(" or "))
    }

    pub(super) fn crest(&self, ui: &SkinUi, c: Pos2, rules: &Rules, people: &str, name: &str) {
        ui.label(c + vec2(0., -19.), Align2::CENTER_CENTER, name, "title");
        ui.label(
            c + vec2(0., 8.),
            Align2::CENTER_CENTER,
            "Homeland",
            "caption",
        );
        let home = self.home(rules, people);
        ui.label(c + vec2(0., 28.), Align2::CENTER_CENTER, &home, "quiet");
    }

    pub(super) fn button(&mut self, ui: &SkinUi, left: Rect, people: &str) {
        let label = format!(
            "Arrival & factions  ·  {}",
            self.cities[&self.start[people]].name
        );
        let at = Rect::from_center_size(pos2(left.center().x, 823.), vec2(324., 36.));
        if ui
            .button("arrival", at, &label, ButtonKind::Normal, true)
            .clicked
        {
            self.open = true;
        }
    }

    pub(super) fn draw(&mut self, ui: &SkinUi, rules: &Rules, d: &Draft) {
        if !self.open {
            return;
        }
        let rect = Rect::from_center_size((ui.size() * 0.5).to_pos2(), vec2(1170., 712.));
        let win = ui.window(
            Window::titled("arrival-info", rect, "Arrival and faction standing").modal().dim(0.96),
        );
        let at = rect.min + vec2(42., 74.);
        let start = &self.start[&d.people];
        let patron = d
            .deity
            .as_deref()
            .and_then(|id| rules.character.deities.iter().find(|p| p.id == id))
            .map_or("No deity", |p| p.name.as_str());
        let identity = format!(
            "{} {}   ·   {}   ·   Homeland   {}",
            rules.races[&d.people].name,
            rules.classes[&d.class].name,
            patron,
            self.home(rules, &d.people)
        );
        ui.label(at, Align2::LEFT_CENTER, &identity, "heading");
        let arrival = format!("You arrive and bind at {} market. If you join a friend’s game, you start beside your host.", self.cities[start].name);
        ui.label(at + vec2(0., 34.), Align2::LEFT_CENTER, &arrival, "body");
        ui.label(at+vec2(0., 65.), Align2::LEFT_CENTER,
            "Your people, calling and deity shape your reputation. Your actions can change it. Watch patrols are only one of the dangers abroad.", "quiet");
        for (x, label) in [
            (0., "City"),
            (159., "Faction"),
            (433., "Standing"),
            (660., "Local watch"),
        ] {
            ui.label(at + vec2(x, 109.), Align2::LEFT_CENTER, label, "caption");
        }
        let rows = std::iter::once(&self.cities[start]).chain(
            self.cities
                .iter()
                .filter(|(id, _)| *id != start)
                .map(|(_, city)| city),
        );
        for (i, city) in rows.enumerate() {
            let p = at + vec2(0., 144. + 38. * i as f32);
            let Ok(value) =
                rules.starting_standing(&d.people, &d.class, d.deity.as_deref(), &city.faction)
            else {
                continue;
            };
            let tier = rules.tier_of(value);
            let danger = matches!(tier.guards, Guards::Attack | Guards::Warn);
            let color = ui.skin().color(if danger { "bad" } else { "text" });
            ui.label(
                p,
                Align2::LEFT_CENTER,
                &city.name,
                if i == 0 { "heading" } else { "body" },
            );
            ui.label(
                p + vec2(159., 0.),
                Align2::LEFT_CENTER,
                &rules.faction(&city.faction).unwrap().name,
                "body",
            );
            let score = format!("{}  {}", tier.name, standing_score(value));
            ui.label_colored(
                p + vec2(433., 0.),
                Align2::LEFT_CENTER,
                &score,
                "body",
                color,
            );
            if city.posted {
                ui.label_colored(
                    p + vec2(660., 0.),
                    Align2::LEFT_CENTER,
                    guard_reaction(tier.guards),
                    "body",
                    color,
                );
            } else {
                ui.label(
                    p + vec2(660., 0.),
                    Align2::LEFT_CENTER,
                    "No local watch listed",
                    "quiet",
                );
            }
        }
        ui.label(
            pos2(rect.center().x, rect.bottom() - 83.),
            Align2::CENTER_CENTER,
            &self.invitation(rules, &d.people),
            "value",
        );
        let back =
            Rect::from_center_size(pos2(rect.center().x, rect.bottom() - 45.), vec2(230., 39.));
        if win.closed
            || ui
                .button(
                    "arrival-back",
                    back,
                    "Back to character",
                    ButtonKind::Normal,
                    true,
                )
                .clicked
        {
            self.open = false;
        }
    }
}

fn first_sentence(text: &str) -> &str {
    text.split_inclusive('.').next().unwrap_or_default()
}

impl State {
    pub(super) fn calling_picker(&mut self, ui: &SkinUi, left: Rect, now: f32) {
        let rules = self.rules;
        let allowed = rules.classes_of(&self.draft.people).unwrap_or_default();
        let cx = left.center().x;
        ui.label(pos2(cx, 431.), Align2::CENTER_CENTER, "Calling", "caption");
        let mut picked = None;
        let tips = !self.overview.is_open() && !self.arrival.open;
        for (i, (id, class)) in rules.classes.iter().enumerate() {
            let at = pos2(
                left.min.x + 42. + (i % 2) as f32 * 166.,
                457. + (i / 2) as f32 * 31.,
            );
            let active = allowed.contains(id);
            let selected = self.draft.class == *id;
            let sigil = format!("img/front/sigil_{id}.webp");
            let icon = ui.medallion(
                ("class", i),
                at,
                14.,
                Glyph::Image(&sigil),
                "",
                selected,
                active,
            );
            let label = Rect::from_min_size(at + vec2(14., -15.), vec2(135., 30.));
            let hit = ui.hit_rect(("calling-name", i), label);
            ui.label_faded(
                at + vec2(21., 0.),
                Align2::LEFT_CENTER,
                &class.name,
                if selected { "value" } else { "body" },
                if active { 1. } else { 0.46 },
            );
            if active && (icon.clicked || hit.clicked) {
                picked = Some(id.clone());
            }
            // Disabled medallions suppress hits. Still explain who can take this calling.
            if tips
                && ui.pointer().is_some_and(|p| {
                    label
                        .union(Rect::from_center_size(at, vec2(28., 28.)))
                        .contains(p)
                })
            {
                let mut lines = vec![(class.description.as_str(), "body")];
                let eligible;
                if !active {
                    let peoples = rules
                        .character
                        .races
                        .iter()
                        .filter(|(_, r)| r.classes.contains(id))
                        .map(|(key, _)| rules.races[key].name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ");
                    eligible = format!("Available to {peoples}.");
                    lines.push((eligible.as_str(), "quiet"));
                }
                ui.tooltip(
                    ("calling-tip", i),
                    pos2(left.max.x + 8., at.y - 28.),
                    &Tooltip {
                        title: &class.name,
                        title_color: None,
                        lines: &lines,
                        width: 316.,
                    },
                );
            }
        }
        if let Some(id) = picked {
            self.set_class(&id);
        }
        let Some(selected) = rules.classes.get(&self.draft.class) else {
            return;
        };
        ui.paragraph(
            pos2(left.min.x + 24., 665.),
            322.,
            first_sentence(&selected.description),
            "quiet",
        );
        let button = |dx| Rect::from_center_size(pos2(cx + dx, 719.), vec2(157., 34.));
        if ui
            .button(
                "class_overview",
                button(-83.),
                "Class overview",
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            self.overview.open(
                rules,
                &self.draft.class,
                &self.draft.people,
                self.draft.difficulty,
            );
        }
        if ui
            .button(
                "manual",
                button(83.),
                "Player manual",
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            if let Err(message) = crate::manual::open() {
                self.say(message, now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_creator_keeps_homelands_separate_from_first_arrivals() {
        let rules = solvane_rules::test_rules();
        let data = Arrival::load(&crate::game_root(), rules).unwrap();
        assert_eq!(data.home(rules, "elf"), "Sylvaris");
        assert_eq!(data.home(rules, "human"), "Valenport · Oakhaven");
        assert_eq!(data.home(rules, "goblin"), "Cinderwick");
        for people in rules.races.keys() {
            assert_eq!(data.start[people], "cinderwick");
            assert!(!data.home(rules, people).is_empty());
        }
        let watch = &data.cities["cinderwick"];
        assert!(watch.posted);
        assert!(data.cities["oakhaven"].posted);
        assert!(!data.cities["sylvaris"].posted);
        for (people, race) in &rules.character.races {
            for class in &race.classes {
                for deity in rules.deities_of(people, class).unwrap() {
                    let score = rules
                        .starting_standing(people, class, deity.as_deref(), &watch.faction)
                        .unwrap();
                    assert!(!matches!(
                        rules.tier_of(score).guards,
                        Guards::Attack | Guards::Warn
                    ));
                }
            }
        }
    }

    #[test]
    fn homeward_directions_only_offer_real_gates() {
        let rules = solvane_rules::test_rules();
        let data = Arrival::load(&crate::game_root(), rules).unwrap();
        assert_eq!(data.cities.values().filter(|c| c.gate).count(), 9);
        assert!(data
            .invitation(rules, "human")
            .contains("Valenport or Oakhaven"));
        assert!(data.invitation(rules, "elf").contains("visit Sylvaris"));
        assert!(data
            .invitation(rules, "umbral")
            .contains("no direct gate to Nyx-Vael"));
        assert!(data.invitation(rules, "goblin").contains("Rissa Brass"));
    }

    #[test]
    fn every_sigil_has_a_name_and_a_short_playable_description() {
        let rules = solvane_rules::test_rules();
        let mut lines = std::collections::BTreeSet::new();
        for (id, class) in &rules.classes {
            assert!(!class.name.is_empty());
            let sentence = first_sentence(&class.description);
            assert!(
                sentence.ends_with('.') && sentence.chars().count() <= 70,
                "{id}"
            );
            assert!(lines.insert(sentence));
            assert!(crate::game_root()
                .join(format!("ui/img/front/sigil_{id}.webp"))
                .is_file());
        }
    }
}
