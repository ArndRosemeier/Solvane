//! Dress the fresh character from the same roll the save receives. New
//! characters have the base clothes and plain weapons, no earned armour.
use crate::clips::{ClipBook, StyleHolds};
use crate::held::{displayed_items, read_model, worn_grip};
use crate::intent::PlayerId;
use crate::items_look::ItemLooks;
use actors_core::grip::GripMark;
use engine::prelude::*;
use solvane_rules::Rules;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(super) fn seed(face_seed: u64) -> u64 {
    face_seed ^ 0x5eed
}

struct Prepared {
    parts: Vec<PreparedMesh>,
    marks: BTreeMap<String, GripMark>,
}

#[derive(Clone)]
pub(super) struct Rack {
    root: PathBuf,
    pub(super) looks: ItemLooks,
    book: Arc<ClipBook>,
    cache: BTreeMap<String, Arc<Prepared>>,
}

struct Choice {
    file: String,
    slot: u8,
    shield: bool,
    holds: StyleHolds,
}

pub(super) struct Weapon {
    file: String,
    prepared: Arc<Prepared>,
    parts: Vec<PreparedMesh>,
    bone: &'static str,
    local: Place,
}

impl Rack {
    pub(super) fn load(root: &Path) -> EngineResult<Self> {
        let data = root.join("../data/looks");
        let book = ClipBook::load(data.join("clips.json"))
            .map_err(|e| EngineError::InvalidValue(e.to_string()))?;
        Ok(Self {
            root: root.into(),
            looks: ItemLooks::load(data.join("items.json")).map_err(EngineError::InvalidValue)?,
            book: Arc::new(book),
            cache: BTreeMap::new(),
        })
    }

    fn choices(&self, rules: &Rules, class: &str, face_seed: u64) -> EngineResult<Vec<Choice>> {
        let bad = EngineError::InvalidValue;
        let inv = crate::host::starting_inventory(
            rules,
            class,
            rules.character.start.level,
            PlayerId(0),
            seed(face_seed),
        )
        .map_err(bad)?;
        let gear = rules
            .worn_gear(class, &inv.worn(), false)
            .map_err(|e| bad(e.to_string()))?;
        let style = rules
            .class(class)
            .map_err(|e| bad(e.to_string()))?
            .weapon
            .style;
        let mut weapons = vec![];
        for (i, _) in displayed_items(gear.ranged_weapon, |i| inv.worn_at(i).map(|s| s.id)) {
            let item = inv
                .worn_at(i)
                .and_then(|s| s.thing.gear())
                .ok_or_else(|| bad(format!("missing starting weapon for {class}")))?;
            let kind = &rules.base(&item.base).map_err(|e| bad(e.to_string()))?.kind;
            let holds = self
                .book
                .holds_in(&self.book.way(style, Some(kind)))
                .unwrap_or_default();
            let file = self
                .looks
                .held_model(&item.base, rules.tier_for(item.ilvl).tier)
                .ok_or_else(|| bad(format!("no model for {}", item.base)))?;
            weapons.push(Choice {
                file,
                slot: i,
                shield: item.block > 0.,
                holds,
            });
        }
        Ok(weapons)
    }

    /// On the existing dressing worker. Share files across bodies but fit
    /// the grip to this skeleton, including when switching peoples.
    pub(super) fn fit(
        &self,
        rules: &Rules,
        class: &str,
        face_seed: u64,
        model: &AnimatedModel,
    ) -> EngineResult<Vec<Weapon>> {
        let bad = EngineError::InvalidValue;
        let mut weapons = vec![];
        for Choice {
            file,
            slot,
            shield,
            holds,
        } in self.choices(rules, class, face_seed)?
        {
            let prepared = match self.cache.get(&file) {
                Some(p) => p.clone(),
                None => {
                    let held = read_model(&self.root, &file).map_err(bad)?;
                    Arc::new(Prepared {
                        parts: held.parts.into_iter().map(Mesh::prepare).collect(),
                        marks: held.marks,
                    })
                }
            };
            let (bone, local) = worn_grip(model, &prepared.marks, slot, shield, &holds)
                .ok_or_else(|| bad(format!("cannot fit {file} to the preview hand")))?;
            weapons.push(Weapon {
                file,
                parts: prepared.parts.clone(),
                prepared,
                bone,
                local,
            });
        }
        Ok(weapons)
    }

    pub(super) fn mount(
        &mut self,
        world: &mut World,
        figure: EntityId,
        weapon: Weapon,
        held: &mut Vec<EntityId>,
    ) -> EngineResult<()> {
        for mesh in weapon.parts {
            let part = world.spawn_prepared(mesh);
            held.push(part);
            world.attach_to_bone(part, figure, weapon.bone, weapon.local)?;
        }
        self.cache.insert(weapon.file, weapon.prepared);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::Base;
    use crate::outfit::{outfit, Wear};
    use solvane_rules::inventory::{paperdoll_index, MAIN_HAND};
    use solvane_rules::items::Slot;
    use solvane_rules::save::{Body, NewCharacter};

    #[test]
    fn the_dais_shows_the_weapon_and_clothes_the_new_character_gets() {
        let root = crate::game_root();
        let rules = solvane_rules::test_rules();
        let rack = Rack::load(&root).unwrap();
        let mut plain: Vec<_> = rack
            .looks
            .armour
            .base_outfit
            .iter()
            .map(|g| Wear::plain(g.clone(), None))
            .collect();
        plain.sort();
        for class in rules.classes.keys() {
            let (people, race) = rules
                .character
                .races
                .iter()
                .find(|(_, r)| r.classes.contains(class))
                .unwrap();
            let base = Base::find(&root, people, Body::F).unwrap();
            for face_seed in [1, 23, 99] {
                let mut look = crate::townsfolk::rolled_look(&base, Body::F, face_seed, None);
                look.height_m = race.height_m[0];
                let draft = NewCharacter {
                    name: "Rin".into(),
                    people: people.clone(),
                    class: class.clone(),
                    deity: rules.deities_of(people, class).unwrap()[0].clone(),
                    look,
                    world: "Veridia".into(),
                    seed: seed(face_seed),
                };
                let inv = rules.new_character(&draft, "test", 0).unwrap().inventory;
                assert_eq!(outfit(&rules, &rack.looks, &inv), plain);
                let choices = rack.choices(&rules, class, face_seed).unwrap();
                assert_eq!(choices.len(), 1, "{class}");
                let ranged = paperdoll_index(Slot::Ranged);
                let slot = if inv.worn_at(ranged).is_some() {
                    ranged
                } else {
                    MAIN_HAND
                };
                let item = inv.worn_at(slot).unwrap().thing.gear().unwrap();
                let file = rack
                    .looks
                    .held_model(&item.base, rules.tier_for(item.ilvl).tier)
                    .unwrap();
                assert_eq!(choices[0].slot, slot, "{class}");
                assert_eq!(choices[0].file, file, "{class}");
            }
        }
    }

    #[test]
    #[ignore = "slow: loads two player bodies and real weapon models through Engine"]
    fn melee_and_bow_weapons_fit_both_sizes_and_leave_with_the_figure() {
        let root = crate::game_root();
        let rules = solvane_rules::test_rules();
        let mut rack = Rack::load(&root).unwrap();
        let mut world = World::new();
        let mut show = crate::front::Showroom::default();
        for (people, body) in [("halfling", Body::F), ("giantkin", Body::M)] {
            let base = Base::find(&root, people, body).unwrap();
            let model = Arc::new(base.model().unwrap());
            let figure = world
                .spawn_animated_shared(model.clone(), Place::default())
                .unwrap();
            for (class, bone) in [("warrior", "hand_r"), ("ranger", "hand_l")] {
                let mut gear = rack.fit(&rules, class, 1, &model).unwrap();
                let weapon = gear.pop().unwrap();
                assert_eq!(weapon.bone, bone);
                rack.mount(&mut world, figure, weapon, &mut show.held)
                    .unwrap();
                assert!(!show.held.is_empty());
                show.empty_hands(&mut world);
                assert_eq!(world.entity_count(), 0);
            }
            world.despawn(figure);
        }
    }
}
