//! Watch a lesson on the character being made, without creating a save.
use super::*;
use crate::ability_dialog::{AbilityDialog, Shown};
use crate::bodies::CreatureModels;
use crate::dojo::Dojo;
use crate::fx::SpellFx;
use crate::host::{Avatar, Host, Kit, OpenGround, PlayerLook};
use engine::ui_skin::SkinUi;

pub(super) struct Demo {
    pub(super) dojo: Dojo,
    spells: SpellFx,
    dialog: AbilityDialog,
    copy: Option<Avatar>,
}

impl Demo {
    fn new(rack: &preview::Rack) -> EngineResult<Self> {
        let root = &rack.root;
        Ok(Self {
            dojo: Dojo::new(root, (*rack.book).clone(), rack.looks.clone())?.in_title(),
            spells: SpellFx::load(&root.join("../data/fx.json"), &root.join("assets/fx"))
                .map_err(EngineError::InvalidValue)?,
            dialog: AbilityDialog::default(),
            copy: None,
        })
    }

    fn start(&mut self, rules: &'static Rules, draft: &Draft, shown: Shown) -> EngineResult<()> {
        let mut host = Host::new(rules, OpenGround, "Dojo", vec![]);
        let mut kit = Kit::new(&draft.class, &draft.people, shown.level);
        kit.untrained.insert(shown.id.clone());
        let name = if draft.name.trim().is_empty() { "You" } else { draft.name.trim() };
        let me = host.join_as(name, kit, [0.; 3], 0.).map_err(EngineError::InvalidValue)?;
        let mut copy = host.player(me).expect("just joined").clone();
        copy.look = Some(PlayerLook { people: draft.people.clone(), look: draft.look.clone() });
        self.copy = Some(copy);
        self.dialog.overview(shown);
        Ok(())
    }

    fn draw(&mut self, world: &mut World, frame: &Frame, ui: &SkinUi,
            rules: &'static Rules, models: Option<&CreatureModels>) -> EngineResult<()> {
        let (Some(id), Some(copy)) = (self.dialog.showing(), &self.copy) else { return Ok(()) };
        // ScreenView inherits the main lens. The portrait lens sees only a handspan.
        world.set_camera_lens(55.0, 0.05);
        let (marks, status) = match models {
            Some(models) => self.dojo.demonstrate(
                world, rules, &self.spells, copy, id, || None, models, ui.size(), frame.dt,
            )?,
            None => (vec![], "Preparing the training room…".into()),
        };
        // The front loop returns to the title hall at the start of each frame.
        self.dojo.title_camera(world)?;
        world.report("front_dojo_rounds", self.dojo.rounds().0);
        let keys = crate::options::Controls::default().keys();
        let out = self.dialog.draw(ui, rules, &status, &marks, &mut self.dojo, &frame.input, &keys, &[]);
        if out.pane.is_none() {
            self.dojo.hide(world, rules)?;
            self.copy = None;
        }
        Ok(())
    }
}

impl State {
    pub(super) fn creation(&mut self, world: &mut World, frame: &Frame, ui: &SkinUi,
                           models: Option<&CreatureModels>) -> EngineResult<()> {
        if !self.demo.as_ref().is_some_and(|d| d.dialog.is_open()) {
            self.create_screen(ui, frame.time);
            self.overview.draw(ui, self.rules, Some(&self.lessons), &|npc| {
                self.arrival.town_name(&npc.town)
            });
            self.arrival.draw(ui, self.rules, &self.draft);
            if let Some(shown) = self.overview.take_preview() {
                if self.demo.is_none() {
                    self.demo = Some(Demo::new(&self.rack)?);
                }
                self.demo.as_mut().unwrap().start(self.rules, &self.draft, shown)?;
            }
        }
        if let Some(demo) = &mut self.demo {
            demo.draw(world, frame, ui, self.rules, models)?;
        }
        Ok(())
    }
}
