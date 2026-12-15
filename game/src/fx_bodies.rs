//! Creatures whose body is mostly medium: the grave-wisp's see-through veil,
//! the dust devil's column of whirling sand. Their model (an AssetGenerator
//! carrier: a heart-light, stones and twigs) carries the clips and what is
//! solid; the medium is Engine effect volumes (`FxVolume`) that follow it,
//! listed per model in `data/looks/creatures.json` (`volumes`).
//!
//! Volumes are drawn only near the camera ([`NEAR_M`]): far off the carrier
//! alone shows. They fade in when the body comes near and fade out when it
//! dies ([`FADE_DIE_S`]) or goes away.

use engine::prelude::*;
use serde::Deserialize;

/// Volumes are drawn while the body is this close to the camera (metres).
pub const NEAR_M: f32 = 140.0;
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
    pub radius: f32,
    /// A standing capsule this long (the straight part), 0 a ball.
    #[serde(default)]
    pub length: f32,
    /// The capsule's radius at its top as a share of `radius` (Engine
    /// `taper`: 0.5 a hood, 2 a column spreading upward).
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
}

/// The volumes of one living (or dying) body.
#[derive(Default)]
pub struct FxBody {
    ids: Vec<FxVolumeId>,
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
        looks: &[VolumeLook],
        feet: Vec3,
        yaw_deg: f32,
        scale: f32,
        alive: bool,
        time: f32,
        dt: f32,
        seed: u32,
    ) -> EngineResult<()> {
        if looks.is_empty() {
            return Ok(());
        }
        let near = world.camera().eye().distance(feet) < NEAR_M;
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
        if self.fade <= 0.0 {
            self.remove(world);
            return Ok(());
        }
        let turn = Quat::from_rotation_y(yaw_deg.to_radians());
        if self.ids.is_empty() {
            for (i, l) in looks.iter().enumerate() {
                let v = l
                    .volume(scale, self.fade)
                    .seed(seed.wrapping_mul(31).wrapping_add(i as u32));
                self.ids.push(world.fx_volumes_mut().spawn(v)?);
            }
        }
        for (i, (l, id)) in looks.iter().zip(&self.ids).enumerate() {
            let base = match &l.bone {
                Some(b) => world.bone_transform(entity, b)?.w_axis.truncate(),
                None => feet,
            };
            let k = i as f32 * 1.7 + seed as f32 * 0.37;
            let drift = Vec3::new((time * 0.7 + k).sin(), 0.0, (time * 0.53 + k).cos()) * l.sway;
            let center = base + turn * ((Vec3::from_array(l.at) + drift) * scale);
            let v = l.volume(scale, self.fade);
            if let Some(cur) = world.fx_volumes_mut().get_mut(*id) {
                let seed = cur.seed;
                *cur = FxVolume {
                    center,
                    flow: turn * v.flow,
                    seed,
                    ..v
                };
            }
        }
        Ok(())
    }

    /// Takes its volumes out of the world (the body is gone).
    pub fn remove(&mut self, world: &mut World) {
        for id in self.ids.drain(..) {
            world.fx_volumes_mut().remove(id);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_looks_of_the_effect_creatures_make_valid_volumes() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../data/looks/creatures.json");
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
