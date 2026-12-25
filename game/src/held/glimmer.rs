//! Two shared emission channels, no new light sources or mesh uploads per tick:
//! a private cue for this viewer, and the slow change of hue shared by
//! decorative finishes. Their numbers are in [`crate::glow`].
use super::*;
use crate::items_look::Enchantments;
use solvane_rules::{Item, Rules};

use crate::glow::{GEAR_SHEEN as SHEEN, TREASURE_SEEKER as SEEKER};

#[derive(Default)]
pub(super) struct Glimmer {
    pub local: bool,
    pub seeking: bool,
    last: Option<f32>,
    strength: f32,
}

fn colour([r, g, b]: [u8; 3]) -> Color {
    Color::rgb(r, g, b)
}

fn signal(distance: Option<f32>, radius: f32) -> f32 {
    distance.map_or(0., |d| engine::ease::ease(1. - d / radius))
}

impl Glimmer {
    /// Puts an enchantment's sheen on a metal part (grips stay as they are).
    pub fn finish(&mut self, rules: &Rules, looks: &Enchantments, item: &Item, mesh: &mut Mesh) {
        let cap = rules.items.rarities[&item.rarity].emissive_cap;
        if cap <= 0. || item.aspect.is_none() {
            return;
        }
        let mut mat = mesh.surface_material();
        // Keep authored lights intact.
        if mat.emission > 0. || mat.glow_channel != 0 {
            return;
        }
        let seeker = self.local && rules.aspect_tags(item).any(|tag| tag == "treasure_seeker");
        let (channel, strength) = if seeker {
            self.seeking = true;
            (SEEKER, looks.seeker_strength)
        } else {
            (SHEEN, looks.sheen_strength)
        };
        mat.emission = strength.min(cap);
        mesh.set_surface_material(mat.on_glow_channel(channel));
    }

    pub fn animate(
        &mut self,
        world: &mut World,
        host: &Host,
        player: &Avatar,
        looks: &Enchantments,
    ) -> EngineResult<()> {
        if !self.local {
            return Ok(());
        }
        let t = host.time_s();
        let dt = self.last.map_or(1., |last| t - last);
        if (0.0..0.1).contains(&dt) {
            return Ok(());
        }
        self.last = Some(t);
        let phase = (std::f32::consts::TAU * t / looks.sheen_period_s).sin() * 0.5 + 0.5;
        let [a, b] = looks.sheen_colours.map(colour);
        world.set_glow_channel(SHEEN, 1., Some(a.lerp(b, phase)))?;
        if self.seeking || self.strength > 0. {
            let r = looks.treasure_radius_m;
            let target = if self.seeking && player.dead_since.is_none() {
                signal(host.treasure_distance(player.feet, r), r)
            } else {
                0.
            };
            self.strength += (target - self.strength) * (1. - (-6. * dt.abs()).exp());
            if self.strength < 0.001 {
                self.strength = 0.;
            }
            world.set_glow_channel(SEEKER, self.strength, Some(colour(looks.treasure_colour)))?;
        }
        Ok(())
    }
}

#[test]
fn the_blade_is_quiet_outside_the_radius_or_after_claiming() {
    assert_eq!(signal(None, 30.), 0.);
    assert_eq!(signal(Some(31.), 30.), 0.);
    assert_eq!(signal(Some(15.), 30.), 0.5);
    assert_eq!(signal(Some(0.), 30.), 1.);
}

#[test]
#[ignore = "slow: load actual blade meshes and their PBR materials"]
fn seeker_works_on_real_blades_at_every_tier() {
    use solvane_rules::{data::Rarity, ItemSpec};
    let root = solvane_base::repo::game();
    let rules = solvane_rules::test_rules();
    let looks = ItemLooks::load(root.join("../data/looks/items.json")).unwrap();
    let aspect = rules
        .loot
        .aspects
        .iter()
        .find(|a| a.id == "treasure_seeker")
        .unwrap();
    for base in &rules.items.bases {
        if !base.drops || !aspect.kinds.as_ref().unwrap().contains(&base.kind) {
            continue;
        }
        let spec = ItemSpec {
            base: base.id.clone(),
            rarity: Rarity::Uncommon,
            ilvl: 5,
            region: None,
            lineage: None,
            quality: None,
            crafted: false,
            class: None,
        };
        let mut item = rules
            .loot(&solvane_rules::LootSource::Exact(&spec), 42)
            .and_then(|d| d.one())
            .unwrap();
        item.aspect = Some(aspect.id.clone());
        for tier in 1..=6 {
            let file = looks.held_model(&base.id, tier).unwrap();
            let mut model = read_model(root, &file).unwrap();
            let mut glimmer = Glimmer {
                local: true,
                ..Default::default()
            };
            for (part, _) in model
                .parts
                .iter_mut()
                .zip(&model.metal)
                .filter(|(_, m)| **m)
            {
                glimmer.finish(&rules, &looks.enchantments, &item, part);
            }
            assert!(
                glimmer.seeking
                    && model.parts.iter().any(|m| {
                        let mat = m.surface_material();
                        mat.glow_channel == SEEKER && mat.emission > 0.
                    }),
                "{file}"
            );
        }
    }
}
