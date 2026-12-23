//! The player's own body under a Racial Illusion: the shown people's base
//! is made on a background thread (like another player's body, remote.rs)
//! and handed over in one piece when it is ready; when the illusion fades
//! the player's own base comes back the same way. Only the drawn body
//! changes: the walker keeps the player's real size.

use crate::bodies::{player_rig_as, PlayerRig};
use crate::character::Base;
use crate::clips::ClipBook;
use engine::prelude::*;
use solvane_rules::data::{Ability, WeaponStyle};
use solvane_rules::save::Look;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};

/// How a character looks under an illusion of `base`'s people: a plain
/// member of that people of the character's body, at the base's own height,
/// with its first hair and colours. Hair pieces, face sliders and palettes
/// belong to one base, so none of the character's own are carried over.
pub fn illusion_look(base: &Base, own: &Look) -> Look {
    let pick = |k: &str| base.look.default.get(k).cloned().unwrap_or_default();
    Look {
        body: own.body,
        height_m: base.height_m(),
        face_seed: own.face_seed,
        persona: own.persona,
        face: Default::default(),
        skin_tone: 0.0,
        hair: pick("hair"),
        beard: pick("beard"),
        hair_colour: base.look.colours.get("hair").copied().or(own.hair_colour),
        skin_colour: None,
        brows: String::new(),
        complexion: String::new(),
        eye_colour: None,
    }
}

/// A body made for one people.
pub struct Made {
    pub rig: PlayerRig,
    pub scale: f32,
    pub face: Vec<(String, f32)>,
}

/// The local player's drawn people, and the body being made for a new one.
pub struct IllusionBody {
    root: PathBuf,
    book: ClipBook,
    style: WeaponStyle,
    /// A bow class's close-arms style ([`player_rig_as`]).
    close: Option<WeaponStyle>,
    abilities: Vec<Ability>,
    look: Look,
    own: String,
    /// The people drawn now.
    shown: String,
    building: Option<(String, Receiver<Result<Made, String>>)>,
}

impl IllusionBody {
    /// For a made character of people `own` with `look`.
    pub fn new(
        root: PathBuf,
        book: ClipBook,
        weapon: &solvane_rules::data::WeaponDef,
        abilities: Vec<Ability>,
        own: String,
        look: Look,
    ) -> Self {
        Self {
            root,
            book,
            style: weapon.style,
            close: weapon.close.as_ref().map(|c| c.style),
            abilities,
            look,
            shown: own.clone(),
            own,
            building: None,
        }
    }

    /// Once a frame with the illusion's people (`None`: none). Returns the
    /// new body once one is ready to replace the drawn one.
    pub fn update(&mut self, illusion: Option<&str>) -> EngineResult<Option<Made>> {
        let want = illusion.unwrap_or(&self.own).to_string();
        if self.building.as_ref().is_some_and(|(p, _)| *p != want) {
            self.building = None;
        }
        if want != self.shown && self.building.is_none() {
            self.start(want.clone());
        }
        let Some((people, rx)) = &self.building else {
            return Ok(None);
        };
        let got = match rx.try_recv() {
            Ok(r) => r,
            Err(std::sync::mpsc::TryRecvError::Empty) => return Ok(None),
            Err(_) => Err("the body thread stopped".to_string()),
        };
        let people = people.clone();
        self.building = None;
        let made = got.map_err(|e| {
            EngineError::InvalidValue(format!("the {people} body could not be made: {e}"))
        })?;
        self.shown = people;
        Ok(Some(made))
    }

    fn start(&mut self, people: String) {
        let (root, book, style, close) =
            (self.root.clone(), self.book.clone(), self.style, self.close);
        let (abilities, look) = (self.abilities.clone(), self.look.clone());
        let own = self.own.clone();
        let p = people.clone();
        let (tx, rx) = channel();
        engine::parallel::spawn_background("illusion body", move || {
            let made = (|| -> EngineResult<Made> {
                let base = Base::find(&root, &p, look.body)?;
                let look = if p == own {
                    look
                } else {
                    illusion_look(&base, &look)
                };
                let rig =
                    player_rig_as(&root, &book, style, close, &abilities, Some((&base, &look)))?;
                Ok(Made {
                    rig,
                    scale: base.scale(&look),
                    face: crate::character::face_weights(&base, &look),
                })
            })();
            let _ = tx.send(made.map_err(|e| e.to_string()));
        })
        .expect("start the illusion body thread");
        self.building = Some((people, rx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a real body (MetaHuman files, clip bake): seconds, so slow.
    #[test]
    #[ignore = "slow: makes a MetaHuman body and bakes its clips"]
    fn an_illusion_makes_the_other_peoples_body_and_brings_back_ones_own() {
        let root = solvane_base::repo::game();
        let rules = solvane_rules::test_rules();
        let class = rules.class("enchanter").unwrap();
        let book = ClipBook::load(root.join("../data/looks/clips.json")).unwrap();
        let human = Base::find(&root, "human", solvane_rules::save::Body::M).unwrap();
        let look = Look {
            hair: "".into(),
            ..illusion_look(
                &human,
                &Look {
                    body: solvane_rules::save::Body::M,
                    height_m: 1.8,
                    face_seed: 7,
                    persona: Default::default(),
                    face: Default::default(),
                    skin_tone: 0.0,
                    hair: String::new(),
                    beard: String::new(),
                    hair_colour: Some(engine::srgb::Srgb([0x3b, 0x26, 0x18])),
                    skin_colour: None,
                    brows: String::new(),
                    complexion: String::new(),
                    eye_colour: None,
                },
            )
        };
        let mut ib = IllusionBody::new(
            root.to_path_buf(),
            book,
            &class.weapon,
            class.abilities.clone(),
            "human".into(),
            look,
        );
        assert!(
            ib.update(None).unwrap().is_none(),
            "no illusion: nothing to make"
        );
        let wait = |ib: &mut IllusionBody, want: Option<&str>| {
            for _ in 0..1200 {
                if let Some(m) = ib.update(want).unwrap() {
                    return m;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            panic!("no body within a minute");
        };
        // Every people's base takes the illusion look (hair, colours).
        for people in crate::character::PEOPLES.iter().filter(|p| **p != "human") {
            let made = wait(&mut ib, Some(people));
            assert!(!made.rig.model.meshes.is_empty() && made.scale > 0.0);
            assert_eq!(ib.shown, *people);
        }
        wait(&mut ib, None);
        assert_eq!(ib.shown, "human");
        // And a woman's look on every people's woman's base.
        for people in crate::character::PEOPLES {
            let base = Base::find(&ib.root, people, solvane_rules::save::Body::F).unwrap();
            let mut own = ib.look.clone();
            own.body = solvane_rules::save::Body::F;
            let look = illusion_look(&base, &own);
            let mut model = base.crowd_model().unwrap();
            crate::character::dress(&mut model, &base, &look)
                .unwrap_or_else(|e| panic!("{people}: {e}"));
        }
    }
}
