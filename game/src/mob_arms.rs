//! The weapons in the hands of mobs: each is the very item that lies in the
//! mob's loot ([`Host::carried`]), as the player's own would look, aged if it
//! is a worn one. Creatures of ours take it in the fist their moulded weapon
//! was cut from ([`crate::bodies::arms`]), people in their finger bones.

use crate::bodies::arms::Grip;
use crate::bodies::CreatureModels;
use crate::clips::Hold;
use crate::held::{hand_local, place_of, read_model, Shelf};
use crate::host::{Host, Mob};
use crate::humanoids::Humanoids;
use crate::items_look::{Aged, ItemLooks};
use actors_core::grip::GripMark;
use engine::mesh::{AlbedoMap, PreparedMesh};
use engine::prelude::*;
use engine::proc::Noise;
use solvane_rules::data::Rarity;
use solvane_rules::{Item, UnitId};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A weapon ready to hang.
struct Ready {
    parts: Vec<PreparedMesh>,
    grip: GripMark,
}

/// A weapon's file and how it has aged (its tier, for a worn one).
type Kind = (String, Option<u32>);

/// How a body's hand holds its weapon.
enum Hand {
    Fist {
        grip: Grip,
        size: f32,
    },
    Fingers {
        body: Arc<AnimatedModel>,
        side: &'static str,
        hold: Hold,
    },
}

impl Hand {
    /// The bone it hangs on, and where.
    fn hang(&self, mark: &GripMark) -> Option<(String, Place)> {
        Some(match self {
            Hand::Fist { grip, size } => (grip.bone.clone(), place_of(grip.hang(mark, *size))),
            Hand::Fingers { body, side, hold } => {
                let local = hand_local(body, side, mark, hold, None)?;
                (format!("hand_{side}"), place_of(local))
            }
        })
    }
}

/// A weapon on its way into a hand: its model may still be read.
pub struct Coming {
    kind: Kind,
    hand: Hand,
}

/// What a mob's body is made of, by what it carries.
pub struct Bearer {
    pub model: Arc<AnimatedModel>,
    /// It may have a weapon, and has none.
    pub bare: bool,
    pub carries: Option<Item>,
    pub coming: Option<Coming>,
}

/// The weapons of the mobs, read once each.
pub struct MobArms {
    root: PathBuf,
    looks: ItemLooks,
    shelf: Shelf<Kind, Ready>,
}

impl MobArms {
    pub fn new(root: &Path, looks: ItemLooks) -> Self {
        MobArms {
            root: root.to_path_buf(),
            looks,
            shelf: Shelf::default(),
        }
    }

    /// The body for mob `unit`, wearing `model`.
    pub fn bearer(
        &self,
        host: &Host,
        unit: UnitId,
        mob: &Mob,
        model: &str,
        models: &CreatureModels,
        people: &Humanoids,
    ) -> EngineResult<Bearer> {
        let carries = host.carried(unit);
        self.bearing(
            host.rules(),
            mob.arms.is_some(),
            carries,
            model,
            models,
            people,
        )
    }

    /// [`MobArms::bearer`] for a body that `may` have a weapon and `carries` this one.
    pub fn bearing(
        &self,
        rules: &solvane_rules::Rules,
        may: bool,
        carries: Option<Item>,
        model: &str,
        models: &CreatureModels,
        people: &Humanoids,
    ) -> EngineResult<Bearer> {
        let cm = &models.models[model];
        let hands = cm.hands.as_ref().filter(|_| may);
        let bare = hands.is_some() && carries.is_none();
        let body = match hands {
            Some(h) if bare => &h.bare.model,
            Some(h) => &h.armed,
            None => &cm.model,
        };
        let hand = |item: &Item| match hands {
            Some(h) => Some(Hand::Fist {
                grip: h.grip.clone(),
                size: h.size,
            }),
            None => people
                .hand_for(model, &item.base)
                .map(|(side, hold)| Hand::Fingers {
                    body: cm.model.clone(),
                    side,
                    hold,
                }),
        };
        let coming = match &carries {
            None => None,
            Some(item) => {
                let tier = rules.tier_for(item.ilvl).tier;
                let refuse = |why| {
                    EngineError::InvalidValue(format!("{model} carries {}, but {why}", item.base))
                };
                Some(Coming {
                    kind: (
                        self.looks
                            .held_model(&item.base, tier)
                            .ok_or_else(|| refuse("nothing shows it"))?,
                        (item.rarity == Rarity::Worn).then_some(tier),
                    ),
                    hand: hand(item).ok_or_else(|| refuse("has no hand for it"))?,
                })
            }
        };
        Ok(Bearer {
            model: body.clone(),
            bare,
            carries,
            coming,
        })
    }

    /// Hangs a weapon in the hand of `body` as soon as its model is here, and
    /// adds its parts to `held` (despawn them with the body).
    pub fn hang(
        &mut self,
        world: &mut World,
        body: EntityId,
        coming: &mut Option<Coming>,
        held: &mut Vec<EntityId>,
    ) -> EngineResult<()> {
        let Some(c) = coming else { return Ok(()) };
        let (root, looks, kind) = (self.root.clone(), self.looks.clone(), c.kind.clone());
        if !self
            .shelf
            .settled(&c.kind, move || ready(&root, &looks, &kind))?
        {
            return Ok(());
        }
        if let Some(weapon) = self.shelf.get(&c.kind) {
            let (bone, local) = (c.hand.hang(&weapon.grip)).ok_or_else(|| {
                EngineError::InvalidValue(format!("no hand to hold {}", c.kind.0))
            })?;
            for part in &weapon.parts {
                let e = world.spawn_prepared(part.clone());
                world.attach_to_bone(e, body, &bone, local)?;
                held.push(e);
            }
        }
        *coming = None;
        Ok(())
    }
}

/// Reads a weapon, ages it and does the slow part of its spawn (file work and
/// texels: not for the main thread).
fn ready(root: &Path, looks: &ItemLooks, (file, worn): &Kind) -> Result<Ready, String> {
    let model = read_model(root, file)?;
    let grip = model
        .marks
        .get("grip")
        .ok_or_else(|| format!("{file} has no grip mark"))?
        .clone();
    let aged = worn
        .map(|tier| looks.aged(tier).ok_or("looks/items.json: nothing worn"))
        .transpose()?;
    let mut parts = vec![];
    for mut part in model.parts {
        part.set_sheds_snow(true);
        if let Some(aged) = aged {
            age(&mut part, aged).map_err(|e| e.to_string())?;
        }
        parts.push(part.prepare());
    }
    Ok(Ready { parts, grip })
}

/// Blotches across a weapon's texture.
const BLOTCHES: f32 = 7.0;

/// Years without care: stains eat into the metal and leave it dull, and what
/// is not metal goes grey and dark.
fn age(part: &mut Mesh, aged: Aged) -> EngineResult<()> {
    let Some(mut albedo) = part.albedo().cloned() else {
        return Ok(());
    };
    let mut maps = part.material_maps().cloned().unwrap_or_default();
    let stain = Vec3::from_array(aged.stain.0.map(f32::from));
    let noise = Noise::new(0x0052_5553);
    // How stained a point of the texture is, 0 to 1, with ragged edges.
    let stained = |u: f32, v: f32| {
        let n = 0.5 + 0.9 * noise.fbm2(u * BLOTCHES, v * BLOTCHES, 4, 2.3, 0.6);
        engine::ease::smoothstep(1.0 - aged.share - 0.14, 1.0 - aged.share + 0.14, n)
    };
    let metal_at = |u: f32, v: f32| match &maps.orm {
        Some(orm) => f32::from(orm.rgba[texel(orm, u, v) + 2]) / 255.0,
        None => part.surface_material().metallic,
    };
    let (w, h) = (albedo.width, albedo.height);
    let mut rgba = albedo.rgba.to_vec();
    for (i, px) in rgba.chunks_exact_mut(4).enumerate() {
        let (u, v) = centre(i, w, h);
        let own = Vec3::new(f32::from(px[0]), f32::from(px[1]), f32::from(px[2]));
        let (s, metal) = (stained(u, v), metal_at(u, v));
        // Rust still shows the forging under it.
        let light = 0.65 + 0.35 * own.element_sum() / (3.0 * 255.0);
        let eaten = (own * 0.72).lerp(stain * light, s);
        let grey = Vec3::splat(own.element_sum() / 3.0);
        let weathered = own.lerp(grey, 0.45) * (0.85 - 0.3 * s);
        let c = weathered.lerp(eaten, metal);
        px[..3].copy_from_slice(&c.to_array().map(|x| x.round().clamp(0.0, 255.0) as u8));
    }
    albedo.rgba = rgba.into();
    if let Some(orm) = &mut maps.orm {
        let (w, h) = (orm.width, orm.height);
        let mut texels = orm.rgba.to_vec();
        for (i, px) in texels.chunks_exact_mut(4).enumerate() {
            let (u, v) = centre(i, w, h);
            let s = stained(u, v);
            let toward = |own: u8, to: f32, k: f32| {
                (f32::from(own) + (to * 255.0 - f32::from(own)) * k).round() as u8
            };
            px[1] = toward(px[1], 0.95, 0.35 + 0.6 * s);
            px[2] = toward(px[2], 0.1, 0.9 * s);
        }
        orm.rgba = texels.into();
    }
    part.set_albedo_map(albedo)?;
    part.set_material_maps(maps)
}

/// Where the `i`th texel of a `w` by `h` map lies in it.
fn centre(i: usize, w: u32, h: u32) -> (f32, f32) {
    let (x, y) = (i as u32 % w, i as u32 / w);
    ((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32)
}

/// The first byte of the texel at `u`, `v` (both 0 to 1).
fn texel(map: &AlbedoMap, u: f32, v: f32) -> usize {
    let at = |t: f32, side: u32| ((t * side as f32) as u32).min(side - 1);
    ((at(v, map.height) * map.width + at(u, map.width)) * 4) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encounters::CreatureLooks;
    use crate::humanoids::HumanoidSpec;

    /// Every creature that may carry a weapon can take it in hand, and strikes
    /// with moves made for it: a long shaft in both hands, a blade in one.
    #[test]
    #[ignore = "slow: reads the creature models"]
    fn every_creature_can_hold_what_it_may_carry() {
        let rules = solvane_rules::test_rules();
        let data = solvane_base::repo::data();
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let people = HumanoidSpec::load(data).unwrap();
        let (dir, licensed) = (
            solvane_base::repo::game().join("assets/creatures"),
            solvane_base::repo::assets(),
        );
        let mut models = std::collections::BTreeMap::<String, Vec<&str>>::new();
        let all = rules
            .bestiary
            .creatures
            .iter()
            .map(|c| &c.id)
            .chain(rules.bestiary.bosses.iter().map(|b| &b.id));
        for id in all.filter(|id| !people.has(id) && !rules.arms_of(id).is_empty()) {
            for m in looks.models_of(id).unwrap() {
                models
                    .entry(m.clone())
                    .or_default()
                    .extend(rules.arms_of(id));
            }
        }
        assert!(models.len() > 10, "{}", models.len());
        let mut wrong = vec![];
        for (id, bases) in models {
            let cm = CreatureModels::load_one(&dir, &licensed, &looks, &id).unwrap();
            let Some(hands) = &cm.hands else {
                wrong.push(format!("{id} has no weapon to put another in place of"));
                continue;
            };
            let both = ["staff", "spear", "axe"].contains(&hands.grip.bone.as_str());
            for b in bases {
                let two = rules.base(b).unwrap().slot == solvane_rules::items::Slot::TwoHand;
                if two != both {
                    wrong.push(format!("{id} ({}) may carry {b}", hands.grip.bone));
                }
            }
            // (One with a shield goes on fighting behind it.)
            let shield = cm
                .lively
                .as_ref()
                .is_some_and(|l| l.rig.held(&cm.model).any(|h| h == "shield"));
            if !shield && hands.bare.blows == cm.blows {
                wrong.push(format!("{id} strikes with bare hands as with a weapon"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    #[ignore = "slow: reads and ages weapons"]
    fn a_worn_blade_is_rusty_and_dull() {
        let root = solvane_base::repo::game();
        let looks = ItemLooks::load(solvane_base::repo::data().join("looks/items.json")).unwrap();
        for tier in 1..=6 {
            let file = looks.held_model("sword_1h", tier).unwrap();
            let blade = read_model(root, &file).unwrap().parts.remove(0);
            let mut old = blade.clone();
            age(&mut old, looks.aged(tier).unwrap()).unwrap();
            let mean = |m: &Mesh, c: usize| {
                let t = &m.material_maps().unwrap().orm.as_ref().unwrap().rgba;
                t.iter()
                    .skip(c)
                    .step_by(4)
                    .map(|v| f64::from(*v))
                    .sum::<f64>()
                    / (t.len() / 4) as f64
            };
            assert!(
                mean(&old, 1) > mean(&blade, 1) + 25.0,
                "tier {tier} is as smooth as ever"
            );
            assert!(
                mean(&old, 2) < mean(&blade, 2) * 0.85,
                "tier {tier} is as bright as ever"
            );
        }
    }
}
