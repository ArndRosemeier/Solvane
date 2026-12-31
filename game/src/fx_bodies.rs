//! Creatures whose body is mostly medium: the grave-wisp's see-through veil,
//! the dust devil's column of whirling sand. Their model (an AssetGenerator
//! carrier: a heart-light, stones and twigs) carries the clips and what is
//! solid; the medium is Engine effect volumes (`FxVolume`) that follow it,
//! listed per model in `data/looks/creatures.json` (`volumes`).
//!
//! Volumes are drawn only near the camera ([`NEAR_M`]): far off the carrier
//! alone shows. They fade in when the body comes near and fade out when it
//! dies ([`FADE_DIE_S`]) or goes away.
//!
//! A spirit's own body can be a ghost too ([`GhostLook`], Engine
//! `BodyLook::Ghost`): its model stands there in light and thin air instead
//! of being drawn solid. It fades like the volumes, so it goes unseen past
//! [`NEAR_M`] and is never drawn as a far body.

use engine::prelude::*;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Volumes are drawn while the body is this close to the camera (metres).
pub const NEAR_M: f32 = 140.0;
/// A light that a body carries shines on what is about it while the body is this close to the
/// camera (metres).
const LIT_M: f32 = 60.0;
/// Seconds a body's volumes take to fade in.
pub const FADE_IN_S: f32 = 0.6;
/// Seconds a dying body's volumes take to fade away.
pub const FADE_DIE_S: f32 = 2.0;

/// What the medium is (Engine `FxLook`).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum VolumeKind {
    Glow,
    Smoke,
    Mist,
    Frost,
    Fire,
}

/// The light a volume throws on what is about it: a lamp on a belt. Without shadows, so that a
/// dozen of them cost little.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CarriedLight {
    pub strength: f32,
    pub reach_m: f32,
}

/// One volume of a body's medium, in the body's own frame (metres before
/// the model's `scale`: x to its left... as the model: +y up, +z forward).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct VolumeLook {
    pub look: VolumeKind,
    /// Its centre: from the body's feet, or from `bone` when it names one.
    pub at: [f32; 3],
    /// A bone of the model it rides on (the wisp's heart bobs and lunges
    /// with its clips; the veil follows it). Only the place of the bone's joint (its head) is used.
    #[serde(default)]
    pub bone: Option<String>,
    /// `at` is in the bone's own turning frame (y along the bone), not the
    /// body's: eyes stay in a head that looks round.
    #[serde(default)]
    pub in_bone: bool,
    /// It stands on that place, upright whichever way the bone turns, and
    /// streams in the body's frame: the flame on a torch in the hand.
    #[serde(default)]
    pub stands: bool,
    pub radius: f32,
    /// A standing capsule this long (the straight part), 0 a ball.
    #[serde(default)]
    pub length: f32,
    /// The capsule's radius at its foot as a share of `radius`, which is
    /// the one at its top (Engine `taper`): 2 a flame that thins as it rises,
    /// below 1 one that hangs down to a point and has cooled there.
    #[serde(default = "one")]
    pub taper: f32,
    /// sRGB colour.
    pub color: [u8; 3],
    pub density: f32,
    /// Light it gives off (linear, like emission).
    #[serde(default)]
    pub heat: f32,
    /// How the medium streams through it, m/s in the body's frame.
    #[serde(default)]
    pub flow: [f32; 3],
    /// Main eddy width at model scale one. Zero uses the volume radius.
    #[serde(default)]
    pub flow_scale_m: f32,
    #[serde(default = "five")]
    pub detail: f32,
    #[serde(default = "half")]
    pub turbulence: f32,
    #[serde(default = "half")]
    pub erosion: f32,
    #[serde(default = "one")]
    pub opacity: f32,
    /// How far it drifts round its place (metres), slowly.
    #[serde(default)]
    pub sway: f32,
    /// It lights its surroundings in its own colour.
    #[serde(default)]
    pub light: Option<CarriedLight>,
}

/// A body that is a ghost: how its model shows through the air.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GhostLook {
    /// sRGB colour of its light and its cloth.
    pub color: [u8; 3],
    /// How much of what is behind it one layer hides, 0 to 1: a pale spirit
    /// about 0.3, a wraith of smoke 0.8.
    pub density: f32,
    /// Light of its edges and of the currents in it (linear, like emission).
    pub glow: f32,
    /// The height (metres before the model's `scale`) below which it frays
    /// into wisps; 0 for one that is whole to its feet.
    #[serde(default)]
    pub fray_m: f32,
}

impl GhostLook {
    pub fn validate(&self) -> Result<(), String> {
        if !(0.0..=1.0).contains(&self.density) {
            return Err(format!("density must be 0 to 1, got {}", self.density));
        }
        for (name, v) in [("glow", self.glow), ("fray_m", self.fray_m)] {
            if !(v.is_finite() && v >= 0.0) {
                return Err(format!("{name} must be 0 or more, got {v}"));
            }
        }
        Ok(())
    }

    /// The Engine look on `entity`, drawn at `scale`, faded to `fade`.
    pub fn look(&self, entity: EntityId, scale: f32, fade: f32) -> BodyFx {
        let [r, g, b] = self.color;
        BodyFx {
            glow: self.glow,
            ..BodyFx::ghost(entity, rgb(r, g, b))
        }
        .density(self.density)
        .fray(self.fray_m * scale)
        .amount(fade.clamp(0.0, 1.0))
    }
}

/// What a body is besides its solid model.
#[derive(Clone, Copy, Debug, Default)]
pub struct Medium<'a> {
    pub volumes: &'a [VolumeLook],
    pub ghost: Option<&'a GhostLook>,
}

fn one() -> f32 {
    1.0
}
fn five() -> f32 {
    5.0
}
fn half() -> f32 {
    0.5
}

impl VolumeLook {
    /// The Engine volume at the origin, at `scale`, faded to `fade`.
    pub fn volume(&self, scale: f32, fade: f32) -> FxVolume {
        let look = match self.look {
            VolumeKind::Glow => FxLook::Glow,
            VolumeKind::Smoke => FxLook::Smoke,
            VolumeKind::Mist => FxLook::Mist,
            VolumeKind::Frost => FxLook::Frost,
            VolumeKind::Fire => FxLook::Fire,
        };
        let [r, g, b] = self.color;
        FxVolume {
            look,
            center: Vec3::ZERO,
            radius: self.radius * scale,
            axis: Vec3::Y,
            half_length: self.length * 0.5 * scale,
            color: rgb(r, g, b),
            density: self.density,
            heat: self.heat,
            flow: Vec3::from_array(self.flow) * scale,
            flow_scale_m: self.flow_scale_m * scale,
            detail: self.detail,
            turbulence: self.turbulence,
            erosion: self.erosion,
            opacity: self.opacity * fade.clamp(0.0, 1.0),
            seed: 1,
            taper: self.taper,
        }
    }

    /// The lamp of its light at `at`, carried by `body`.
    fn lamp(&self, light: CarriedLight, at: Vec3, body: EntityId, fade: f32) -> Lamp {
        let [r, g, b] = self.color;
        Lamp::point(at, rgb(r, g, b), light.strength * fade, light.reach_m).flicker(0.1).shadows(false).carried_by(body)
    }
}

/// The lamp of volume `i` as it is now, or none.
fn shine(world: &mut World, lamps: &mut BTreeMap<usize, LampId>, i: usize, lamp: Option<Lamp>) -> EngineResult<()> {
    match (lamp, lamps.get(&i).copied()) {
        (Some(lamp), Some(id)) => world.set_lamp(id, lamp)?,
        (Some(lamp), None) => {
            lamps.insert(i, world.add_lamp(lamp)?);
        }
        (None, Some(id)) => {
            lamps.remove(&i);
            world.remove_lamp(id);
        }
        (None, None) => {}
    }
    Ok(())
}

/// The volumes and the ghost look of one living (or dying) body.
#[derive(Default)]
pub struct FxBody {
    ids: Vec<FxVolumeId>,
    /// Per volume with a light of its own, while it is near enough to shine.
    lamps: BTreeMap<usize, LampId>,
    ghost: Option<BodyFxId>,
    fade: f32,
}

impl FxBody {
    /// Moves, fades, spawns and removes the volumes of the body `entity`
    /// (placed at `feet`, facing `yaw_deg`, drawn at `scale`).
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        world: &mut World,
        entity: EntityId,
        medium: Medium,
        feet: Vec3,
        yaw_deg: f32,
        scale: f32,
        alive: bool,
        time: f32,
        dt: f32,
        seed: u32,
    ) -> EngineResult<()> {
        let looks = medium.volumes;
        if looks.is_empty() && medium.ghost.is_none() {
            return Ok(());
        }
        let away_m = crate::fx::viewer_m(world, feet);
        let near = away_m < NEAR_M;
        let rate = if alive {
            1.0 / FADE_IN_S
        } else {
            1.0 / FADE_DIE_S
        };
        let goal = if alive && near { 1.0 } else { 0.0 };
        self.fade = if self.fade < goal {
            (self.fade + rate * dt).min(goal)
        } else {
            (self.fade - rate * dt).max(goal)
        };
        if let Some(g) = medium.ghost {
            self.show_ghost(world, g.look(entity, scale, self.fade).seed(seed))?;
        }
        if self.fade <= 0.0 {
            self.remove(world);
            return Ok(());
        }
        let upright = Quat::from_rotation_y(yaw_deg.to_radians());
        if self.ids.is_empty() {
            for (i, l) in looks.iter().enumerate() {
                let v = l
                    .volume(scale, self.fade)
                    .seed(seed.wrapping_mul(31).wrapping_add(i as u32));
                self.ids.push(world.fx_volumes_mut().spawn(v)?);
            }
        }
        for (i, (l, id)) in looks.iter().zip(&self.ids).enumerate() {
            let (base, turn) = match &l.bone {
                Some(b) => {
                    let m = world.bone_transform(entity, b)?;
                    let own = m.to_scale_rotation_translation().1;
                    (m.w_axis.truncate(), if l.in_bone { own } else { upright })
                }
                None => (feet, upright),
            };
            let k = i as f32 * 1.7 + seed as f32 * 0.37;
            let drift = Vec3::new((time * 0.7 + k).sin(), 0.0, (time * 0.53 + k).cos()) * l.sway;
            let v = l.volume(scale, self.fade);
            let mut center = base + turn * ((Vec3::from_array(l.at) + drift) * scale);
            let mut stream = turn;
            if l.stands {
                center += Vec3::Y * v.half_length;
                stream = upright;
            }
            if let Some(cur) = world.fx_volumes_mut().get_mut(*id) {
                let seed = cur.seed;
                *cur = FxVolume {
                    center,
                    flow: stream * v.flow,
                    seed,
                    ..v
                };
            }
            if let Some(light) = l.light {
                shine(world, &mut self.lamps, i, (away_m < LIT_M).then(|| l.lamp(light, center, entity, self.fade)))?;
            }
        }
        Ok(())
    }

    /// Puts the ghost look on its body. The model itself is never drawn, so
    /// a ghost that has faded away needs no look to stay unseen.
    pub(crate) fn show_ghost(&mut self, world: &mut World, look: BodyFx) -> EngineResult<()> {
        world.set_unseen(look.entity, true)?;
        if look.amount <= 0.0 {
            // (Nothing left of it, not the last look it had.)
            if let Some(id) = self.ghost.take() {
                world.body_fx_mut().remove(id);
            }
            return Ok(());
        }
        match self.ghost {
            Some(id) => {
                if let Some(cur) = world.body_fx_mut().get_mut(id) {
                    *cur = look;
                }
            }
            None => self.ghost = Some(world.body_fx_mut().spawn(look)?),
        }
        Ok(())
    }

    /// Takes its volumes and its look out of the world (the body is gone).
    pub fn remove(&mut self, world: &mut World) {
        if let Some(id) = self.ghost.take() {
            world.body_fx_mut().remove(id);
        }
        for id in self.ids.drain(..) {
            world.fx_volumes_mut().remove(id);
        }
        for id in std::mem::take(&mut self.lamps).into_values() {
            world.remove_lamp(id);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_looks_of_the_effect_creatures_make_valid_volumes() {
        let path = solvane_base::repo::data().join("looks/creatures.json");
        let looks = crate::encounters::CreatureLooks::load(&path).unwrap();
        for id in ["creature_grave_wisp", "creature_dust_devil"] {
            let m = &looks.models[id];
            assert!(!m.volumes.is_empty(), "{id} has no volumes");
            for v in &m.volumes {
                v.volume(m.scale, 0.5).validate().unwrap();
            }
        }
    }
}
