//! Local adventurers use ordinary co-op guest seats. A companion copy has
//! its own saves per hero and cannot overwrite a playable character.
use super::*;
use solvane_rules::save::Body as Build;

struct Candidate {
    save: CharacterSave,
    dir: SaveDir,
    hired: bool,
    started: Option<f64>,
}

/// Mutate membership only via Roster::recruit and Roster::part.
#[derive(Default)]
pub(super) struct Roster {
    people: Vec<Candidate>,
    selection: usize,
    pub open: bool,
}

impl Roster {
    /// Called by the play loading worker. A damaged companion file must
    /// never be replaced with a fresh character just because it cannot load.
    pub fn load(
        rules: &'static Rules,
        saves: &SaveDir,
        hero: &CharacterSave,
    ) -> EngineResult<Self> {
        let root = saves.root.join("companions").join(hero.file_stem());
        let mut roster = Roster::default();
        let mut offer = |mut c: CharacterSave, hired: bool| {
            if c.file_stem() == hero.file_stem()
                || roster
                    .people
                    .iter()
                    .any(|p| p.save.file_stem() == c.file_stem())
            {
                return;
            }
            let dir = SaveDir::new(
                root.join(if hired { "recruits" } else { "visitors" }),
                rules,
            );
            if dir.taken(&c.name) {
                match dir.load_character(&c.file_stem(), version()) {
                    Ok(saved) if saved.file_stem() == c.file_stem() => c = saved,
                    _ => {
                        solvane_game::glog!("solvane: cannot read companion save for {}", c.name);
                        return;
                    }
                }
            } else {
                // Spawn at the guest seat. A personal grave or bind in a
                // different world must never be collected by the copy.
                c.place = None;
                c.bind = None;
                c.gravestone = None;
                c.gm = false;
                c.played_s = 0.0;
            }
            roster.people.push(Candidate {
                save: c,
                dir,
                hired,
                started: None,
            });
        };
        // A saved adventurer takes precedence over a recruit of the same name.
        for listed in saves.characters(version()) {
            if let Ok(c) = listed.save {
                offer(c, false);
            }
        }
        for (name, class, male, hair, seed) in [
            ("Bram", "warrior", true, "Hair_S_AfroFade", 41),
            ("Nessa", "cleric", false, "Hair_L_AfroCurly", 67),
            ("Orin", "magician", true, "Hair_S_AfroFade", 97),
        ] {
            let mut c = demo_character(rules, name, class, hero.level)?;
            c.look.face_seed = seed;
            c.look.body = if male { Build::M } else { Build::F };
            c.look.hair = hair.into();
            if name == "Bram" {
                c.look.beard = "Beard_S_Full".into();
            }
            if name == "Orin" {
                c.look.hair_colour = "#ac9274".into();
            }
            offer(c, true);
        }
        roster.people.sort_by_key(|p| !p.hired);
        Ok(roster)
    }

    pub fn recruit(&mut self, now: f64) -> Option<CharacterSave> {
        let candidate = self.people.get_mut(self.selection)?;
        if candidate.started.is_some() {
            return None;
        }
        candidate.started = Some(now);
        self.open = false;
        Some(candidate.save.clone())
    }

    pub fn part(&mut self) {
        for p in &mut self.people {
            p.started = None;
        }
        self.open = false;
    }

    pub fn save(
        &mut self,
        host: &Host,
        map: &str,
        played: f64,
    ) -> Result<(), solvane_rules::save::SaveError> {
        for member in &mut self.people {
            let Some(started) = member.started else {
                continue;
            };
            let Some((id, _)) = host
                .players()
                .find(|(id, p)| id.0 != 0 && p.name == member.save.name)
            else {
                continue;
            };
            let total = member.save.played_s + (played - started).max(0.0);
            if let Some(new) = host.character_save(
                id,
                &member.save,
                front::WORLD,
                map,
                total,
                now_s(),
                version(),
            ) {
                member.dir.save_character(&new)?;
                member.save = new;
                member.started = Some(played);
            }
        }
        Ok(())
    }

    pub fn draw(
        &mut self,
        frame: &Frame,
        skin: &UiSkin,
        now: f32,
        party: bool,
        full: bool,
    ) -> Option<MenuPick> {
        use engine::egui::{pos2, vec2, Align2, Rect};
        let ui = frame.ui.skin(skin, now).design_height(900.0);
        let size = ui.size();
        let panel = Rect::from_center_size(pos2(size.x / 2.0, size.y / 2.0), vec2(490., 505.));
        let closed = ui
            .window(
                engine::ui_skin::Window::titled("local_roster", panel, "Travelling companions")
                    .modal(),
            )
            .closed;
        let x = panel.center().x;
        let at = |dy| pos2(x, panel.min.y + dy);
        let row = |dy| Rect::from_center_size(at(dy), vec2(380., 46.));
        if closed
            || ui
                .button("roster_back", row(452.), "Back", ButtonKind::Normal, true)
                .clicked
        {
            self.open = false;
            return None;
        }
        let count = self.people.len();
        if count == 0 {
            return None;
        }
        let arrow = |dx| Rect::from_center_size(at(110.) + vec2(dx, 0.), vec2(48., 46.));
        if ui
            .button(
                "roster_prev",
                arrow(-193.),
                "<",
                ButtonKind::Normal,
                count > 1,
            )
            .clicked
        {
            self.selection = (self.selection + count - 1) % count;
        }
        if ui
            .button(
                "roster_next",
                arrow(193.),
                ">",
                ButtonKind::Normal,
                count > 1,
            )
            .clicked
        {
            self.selection = (self.selection + 1) % count;
        }
        let p = &self.people[self.selection];
        let caption = |dy, text: &str| ui.label(at(dy), Align2::CENTER_CENTER, text, "caption");
        caption(72., &format!("{} of {}", self.selection + 1, count));
        ui.label(at(110.), Align2::CENTER_CENTER, &p.save.name, "body");
        caption(
            148.,
            &format!(
                "Level {}  ·  {}  ·  {}",
                p.save.level, p.save.people, p.save.class
            ),
        );
        caption(
            185.,
            if p.hired {
                "Recruits keep their progress with this hero."
            } else {
                "A separate copy. Your original save stays untouched."
            },
        );
        let invited = p.started.is_some();
        let action = if invited {
            "In your party"
        } else if full {
            "Party full"
        } else if p.hired {
            "Recruit"
        } else {
            "Invite a copy"
        };
        if ui
            .button(
                "roster_invite",
                row(235.),
                action,
                ButtonKind::Primary,
                !invited && !full,
            )
            .clicked
        {
            return Some(MenuPick::Recruit);
        }
        caption(292., "Press Enter in play to ask for help.");
        caption(
            318.,
            &format!(
                "“{}, wait here”   ·   “{}, follow me”",
                p.save.name, p.save.name
            ),
        );
        if ui
            .button(
                "roster_part",
                row(383.),
                "Save and part ways",
                ButtonKind::Normal,
                party,
            )
            .clicked
        {
            return Some(MenuPick::Part);
        }
        None
    }
}
