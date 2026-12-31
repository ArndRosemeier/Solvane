//! The belt lantern: a small lantern hung at the player's hip, so a dark
//! place can be lit without a hand given up for a torch. It swings on its
//! hook as the hips move, and lights itself in the dark (under the rock in
//! a dungeon or a tunnel, or at night) and goes out again in daylight; its key turns it
//! on or off by hand, which holds until the dark next comes or goes.
//! The guards on the roads carry the same one ([`RoadLanterns`]).

use crate::host::Host;
use crate::intent::{Intent, PlayerId};
use engine::prelude::*;
use solvane_rules::fight::UnitId;
use std::collections::BTreeMap;

/// From the hook to the middle of the glass, m.
const HANG_M: f32 = 0.16;
/// Where the hook sits: out to the side of the hips, a little forward and down, m.
const HOOK_SIDE_M: f32 = 0.2;
const HOOK_FORWARD_M: f32 = 0.04;
const HOOK_DOWN_M: f32 = 0.06;
/// How much of its swing it keeps each 1/60 s (the rest the hook damps).
const SWING_KEEP: f32 = 0.93;
/// The light: warm, a little livelier than a lamp, a few rooms' reach.
const LIGHT: (u8, u8, u8) = (255, 168, 92);
/// What burns in a lantern the dead carry.
const COLD: (u8, u8, u8) = (96, 164, 255);
const LIGHT_INTENSITY: f32 = 2.2;
const LIGHT_RANGE_M: f32 = 9.0;
const LIGHT_FLICKER: f32 = 0.08;
/// The glasses: a flame, a cold flame and the green light of the drowned.
pub(crate) const WARM_GLASS: (u8, u8, u8) = (255, 196, 120);
pub(crate) const COLD_GLASS: (u8, u8, u8) = (150, 200, 255);
pub(crate) const GREEN_GLASS: (u8, u8, u8) = (110, 255, 170);
/// A road guard's lantern shines farther: it is there to be seen.
const ROAD_INTENSITY: f32 = 4.0;
const ROAD_RANGE_M: f32 = 16.0;
/// It lights itself from this hour of the evening until this hour of the
/// morning (the world's night, as `places` reckons it).
const NIGHT_FROM_H: f32 = 20.0;
const NIGHT_UNTIL_H: f32 = 6.0;
/// The bone it hangs from: a person's, or a goblin's and its like.
pub(crate) const HIP_BONES: [&str; 2] = ["pelvis", "hips"];

/// A walker this far under the land's top is out of the daylight, m (the
/// lighting itself takes the sun and the sky away from 4 to 8 m under it).
const UNDER_M: f32 = 6.0;

/// Is the walker under a roof the daylight does not reach: in a tunnel
/// through a block, under a natural bridge (Arnd, 2026-12-18: the lantern
/// lights itself in a tunnel)? Read from the lighting's own map of the
/// land's top, so the lantern comes on exactly where the day goes out.
pub fn under_a_roof(world: &World, feet: Vec3) -> bool {
    world
        .land_top()
        .and_then(|top| top.sample(feet.x, feet.z))
        .is_some_and(|top| top - feet.y > UNDER_M)
}

/// The lantern's light at a place. Also what a shot of a dark place
/// carries (calibration `CONT_LANTERN=1`), so that it shows a tunnel as a
/// player with the lantern lit sees it.
pub fn light(at: Vec3) -> Lamp {
    light_of(LIGHT, at)
}

fn light_of((r, g, b): (u8, u8, u8), at: Vec3) -> Lamp {
    Lamp::point(at, rgb(r, g, b), LIGHT_INTENSITY, LIGHT_RANGE_M)
        .shadows(true)
        .flicker(LIGHT_FLICKER)
}

/// Whether lanterns are lit at this hour of the sky (0..24).
pub fn night(hour: f32) -> bool {
    !(NIGHT_UNTIL_H..NIGHT_FROM_H).contains(&hour)
}

/// A burning lantern at somebody's hip: its shape, its light and its swing.
struct Hung {
    glass: EntityId,
    lamp: LampId,
    /// The middle of the glass now and one step ago (the swing).
    at: Option<(Vec3, Vec3)>,
}

impl Hung {
    fn on(world: &mut World, mesh: &Mesh, body: EntityId, lamp: Lamp) -> EngineResult<Self> {
        let glass = world.spawn(mesh.clone());
        // Its own frame and glass would hide its light from everything.
        world.set_casts_shadow(glass, false)?;
        // Its bearer's own body does not darken the far side, and the bearer
        // is lit evenly all over: light only on the side facing the hip,
        // swinging with every step, was distracting (Arnd, 2026-12-17).
        let lamp = world.add_lamp(lamp.carried_by(body).even_on_carrier())?;
        Ok(Hung { glass, lamp, at: None })
    }

    fn put_out(self, world: &mut World) {
        world.despawn(self.glass);
        world.remove_lamp(self.lamp);
    }

    /// It hangs and swings at the hip of `body`.
    fn swing(&mut self, world: &mut World, body: EntityId, dt: f32) -> EngineResult<()> {
        // The hook: at the hip, turned with the body.
        let root = world.world_transform(body)?;
        let fwd = root
            .transform_vector3(Vec3::Z)
            .with_y(0.0)
            .normalize_or(Vec3::Z);
        let side = Vec3::Y.cross(fwd).normalize();
        let [person, creature] = HIP_BONES.map(|bone| world.bone_transform(body, bone));
        let hips = person.or(creature)?.w_axis.truncate();
        let hook = hips + side * HOOK_SIDE_M + fwd * HOOK_FORWARD_M - Vec3::Y * HOOK_DOWN_M;
        // The swing: the glass keeps going and falls, held on its hook.
        let (now, before) = self
            .at
            .unwrap_or((hook - Vec3::Y * HANG_M, hook - Vec3::Y * HANG_M));
        let keep = SWING_KEEP.powf(dt * 60.0);
        let mut next = now + (now - before) * keep - Vec3::Y * 9.8 * dt * dt;
        next = hook + (next - hook).normalize_or(-Vec3::Y) * HANG_M;
        // Never swung in through the leg.
        let out = (next - hook).dot(side);
        if out < 0.0 {
            next -= side * out;
            next = hook + (next - hook).normalize_or(-Vec3::Y) * HANG_M;
        }
        self.at = Some((next, now));
        // Turned so it hangs along hook-to-glass, facing the body's way.
        let yaw = fwd.x.atan2(fwd.z);
        let d = Quat::from_rotation_y(-yaw) * ((next - hook) / HANG_M);
        let roll = d.x.clamp(-1.0, 1.0).asin();
        let pitch = (-d.z).atan2(-d.y);
        world.set_place(
            self.glass,
            Place::new(hook.x, hook.y, hook.z)
                .with_yaw_deg(yaw.to_degrees())
                .with_pitch_deg(pitch.to_degrees())
                .with_roll_deg(roll.to_degrees()),
        )?;
        world.set_lamp_position(self.lamp, next)?;
        // An invisible or hidden bearer's lantern goes unseen with them, as
        // what they hold does (`held::Held::sync`); its light still shines,
        // so the bearer can see where they go.
        let veiled = world.body_fx().veils(body) || world.is_unseen(body);
        if world.is_unseen(self.glass) != veiled {
            world.set_unseen(self.glass, veiled)?;
        }
        Ok(())
    }
}

/// The lanterns of the guards on the roads, lit at night (`Mob::lantern`):
/// one sees a pair coming from afar.
pub struct RoadLanterns {
    mesh: Mesh,
    /// The same with a cold flame, for the dead.
    cold: Mesh,
    /// By the bearer's unit, with the body it hangs on.
    lit: BTreeMap<UnitId, (EntityId, Hung)>,
}

impl RoadLanterns {
    pub fn new() -> EngineResult<Self> {
        Ok(Self { mesh: lantern_mesh(WARM_GLASS)?, cold: lantern_mesh(COLD_GLASS)?, lit: BTreeMap::new() })
    }

    /// How many burn.
    pub fn burning(&self) -> usize {
        self.lit.len()
    }

    /// Every frame: `bearers` are the bodies whose lantern should burn now, and whether they are dead:
    /// the dead carry a cold light.
    pub fn update(&mut self, world: &mut World, bearers: &[(UnitId, EntityId, bool)], dt: f32) -> EngineResult<()> {
        let gone: Vec<UnitId> = (self.lit.iter())
            .filter(|(u, (body, _))| !bearers.iter().any(|(bearer, b, _)| bearer == *u && b == body))
            .map(|(u, _)| *u)
            .collect();
        for u in gone {
            if let Some((_, hung)) = self.lit.remove(&u) {
                hung.put_out(world);
            }
        }
        for &(unit, body, dead) in bearers {
            if !self.lit.contains_key(&unit) {
                // No shadows: several pairs may be about, far from the player.
                let (mesh, colour) = if dead { (&self.cold, COLD) } else { (&self.mesh, LIGHT) };
                let lamp = light_of(colour, Vec3::ZERO).shadows(false).intensity(ROAD_INTENSITY).range(ROAD_RANGE_M);
                self.lit.insert(unit, (body, Hung::on(world, mesh, body, lamp)?));
            }
            if let Some((_, hung)) = self.lit.get_mut(&unit) {
                hung.swing(world, body, dt)?;
            }
        }
        Ok(())
    }
}

pub struct BeltLantern {
    mesh: Mesh,
    shown: Option<Hung>,
    /// Lit by the player's own hand: `Some(on)` until the dark next comes
    /// or goes.
    by_hand: Option<bool>,
    dark: bool,
}

impl BeltLantern {
    pub fn new() -> EngineResult<Self> {
        Ok(Self {
            mesh: lantern_mesh(WARM_GLASS)?,
            shown: None,
            by_hand: None,
            dark: false,
        })
    }

    /// Whether it is lit.
    pub fn lit(&self) -> bool {
        self.shown.is_some()
    }

    /// What the host must hear of it: in the dark enemies see whether it burns.
    pub fn tells(&self, host: &Host, who: PlayerId) -> Option<Intent> {
        let burns = self.lit();
        let news = self.dark && host.player(who).is_some_and(|p| p.lantern != burns);
        news.then_some(Intent::Lantern(burns))
    }

    /// Every frame: `toggle` when its key was pressed, `under_rock` when
    /// the player is in a dungeon under the land or under a tunnel's roof,
    /// `hour` the sky's (0..24).
    pub fn update(
        &mut self,
        world: &mut World,
        body: EntityId,
        under_rock: bool,
        hour: f32,
        toggle: bool,
        dt: f32,
    ) -> EngineResult<()> {
        let dark = under_rock || night(hour);
        if dark != self.dark {
            self.dark = dark;
            self.by_hand = None;
        }
        if toggle {
            self.by_hand = Some(!self.lit());
        }
        let want = self.by_hand.unwrap_or(self.dark);
        if want && self.shown.is_none() {
            self.shown = Some(Hung::on(world, &self.mesh, body, light(Vec3::ZERO))?);
        } else if !want {
            if let Some(hung) = self.shown.take() {
                hung.put_out(world);
            }
        }
        match &mut self.shown {
            Some(hung) => hung.swing(world, body, dt),
            None => Ok(()),
        }
    }
}

/// The lantern, its hook at the origin and hanging down: a ring to hang it
/// by, a dark iron cap and base, four posts round a glass that glows in this colour.
pub(crate) fn lantern_mesh((r, g, b): (u8, u8, u8)) -> EngineResult<Mesh> {
    let iron = rgb(46, 42, 38);
    let c = -HANG_M;
    let mut m = Mesh::new();
    // The bail: a small upright ring at the hook.
    for k in 0..8 {
        let a = k as f32 / 8.0 * std::f32::consts::TAU;
        m.add_box(
            (a.sin() * 0.022, -0.025 + a.cos() * 0.022, 0.0),
            (0.008, 0.008, 0.008),
            iron,
        )?;
    }
    m.add_box((0.0, -0.05, 0.0), (0.012, 0.03, 0.012), iron)?;
    // Cap and base.
    m.add_box((0.0, c + 0.085, 0.0), (0.075, 0.02, 0.075), iron)?;
    m.add_box((0.0, c + 0.105, 0.0), (0.045, 0.02, 0.045), iron)?;
    m.add_box((0.0, c - 0.075, 0.0), (0.08, 0.018, 0.08), iron)?;
    for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.add_box(
            (x * 0.032, c + 0.005, z * 0.032),
            (0.009, 0.16, 0.009),
            iron,
        )?;
    }
    // The glass with the flame behind it.
    let mut glass = Mesh::new();
    glass.add_box((0.0, 0.0, 0.0), (0.054, 0.12, 0.054), rgb(r, g, b))?;
    glass.set_surface_material(SurfaceMaterial {
        emission: 2.6,
        ..SurfaceMaterial::DEFAULT
    });
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.55,
        metallic: 0.6,
        ..SurfaceMaterial::DEFAULT
    });
    m.append_translated(&glass, Vec3::new(0.0, c + 0.005, 0.0))?;
    Ok(m)
}
