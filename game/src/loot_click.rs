//! Looting by hand: a click on a corpse opens its loot, and corpses that
//! hold loot for the player glint in the colour of their best thing.
//!
//! The loot itself lives on the host ([`crate::host_items`]); this is the
//! client's side: which corpse's window is open, what a click answers when
//! there is nothing to open, and the glints. The click comes from the world
//! pick in `main.rs` (a dead unit under the cursor).

use std::collections::BTreeMap;

use engine::prelude::*;
use solvane_rules::data::Rarity;
use solvane_rules::fight::UnitId;

use crate::host::{Host, LOOT_RANGE_M};
use crate::intent::PlayerId;
use crate::item_view::rarity_rgb;

/// The window stays open this much past the loot range, so a step back
/// does not shut it.
const KEEP_OPEN_M: f32 = 1.5;

/// What a click on a corpse did.
#[derive(Clone, Debug, PartialEq)]
pub enum Clicked {
    /// Its loot window is open now.
    Opened,
    /// Nothing opened; a line for the log says why.
    Said(String),
}

/// The player's loot window and the glints on their corpses.
#[derive(Default)]
pub struct LootClick {
    open: Option<UnitId>,
    glints: BTreeMap<UnitId, (EmitterId, Option<Rarity>)>,
}

fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// How far `who` stands from the body of `corpse`.
fn distance(host: &Host, who: PlayerId, corpse: UnitId) -> Option<f32> {
    Some(flat(host.player(who)?.feet, host.mob(corpse)?.feet))
}

impl LootClick {
    /// The corpse whose loot window is open.
    pub fn open(&self) -> Option<UnitId> {
        self.open
    }

    /// Shuts the loot window.
    pub fn close(&mut self) {
        self.open = None;
    }

    /// `who` clicked the dead `unit`: opens its loot when it holds some for
    /// them and they stand within reach, or says why not.
    pub fn corpse(&mut self, host: &Host, who: PlayerId, unit: UnitId) -> Clicked {
        let name = host.unit_name(unit).to_string();
        let mut piles = host.corpses().filter(|(u, _)| *u == unit).peekable();
        if piles.peek().is_none() {
            return Clicked::Said(format!("{name} carries nothing"));
        }
        if !piles.any(|(_, c)| c.owner == who) {
            return Clicked::Said("That is not your loot".into());
        }
        if distance(host, who, unit).is_none_or(|d| d > LOOT_RANGE_M) {
            return Clicked::Said("You are too far away to loot that".into());
        }
        self.open = Some(unit);
        Clicked::Opened
    }

    /// Every frame: the window shuts when its loot is gone or the player
    /// walked off.
    pub fn tick(&mut self, host: &Host, who: PlayerId) {
        let Some(unit) = self.open else { return };
        let holds = host.corpses().any(|(u, c)| u == unit && c.owner == who);
        let near = distance(host, who, unit).is_some_and(|d| d <= LOOT_RANGE_M + KEEP_OPEN_M);
        if !holds || !near {
            self.open = None;
        }
    }

    /// Every frame: a glint over each corpse that holds loot for `who`, in
    /// the colour of the rarest thing on it; gone when the loot is.
    pub fn glints(&mut self, world: &mut World, host: &Host, who: PlayerId) -> EngineResult<()> {
        let mine: BTreeMap<UnitId, (Vec3, Option<Rarity>)> = host
            .corpses()
            .filter(|(_, c)| c.owner == who)
            .filter_map(|(u, c)| {
                let f = host.mob(u)?.feet;
                let best = c
                    .things
                    .iter()
                    .filter_map(|(t, _)| t.gear().map(|g| g.rarity))
                    .max();
                Some((u, (Vec3::from(f), best)))
            })
            .collect();
        let gone: Vec<UnitId> = self
            .glints
            .iter()
            .filter(|(u, (_, best))| mine.get(u).is_none_or(|(_, b)| b != best))
            .map(|(u, _)| *u)
            .collect();
        for u in gone {
            if let Some((id, _)) = self.glints.remove(&u) {
                let _ = world.particles_mut().stop(id);
            }
        }
        for (u, (feet, best)) in mine {
            if !self.glints.contains_key(&u) {
                let id = world.particles_mut().start(glint(feet, best))?;
                self.glints.insert(u, (id, best));
            }
        }
        Ok(())
    }

    /// How many corpses glint (for checks).
    pub fn glinting(&self) -> usize {
        self.glints.len()
    }
}

/// Slow motes of light rising off a body: pale gold for trophies and plain
/// things, the rarity's colour for better gear.
fn glint(feet: Vec3, best: Option<Rarity>) -> ParticleEmitter {
    let [r, g, b] = match best {
        None | Some(Rarity::Common) => [0xF2, 0xD9, 0x8A],
        Some(r) => rarity_rgb(r),
    };
    let light = rgb(r, g, b);
    let pale = rgb(
        r.saturating_add(40),
        g.saturating_add(40),
        b.saturating_add(40),
    );
    ParticleEmitter::new(feet + Vec3::Y * 0.25)
        .with_rate(16.0)
        .with_silhouette(ParticleSilhouette::SoftOrb)
        .with_blend(ParticleBlend::Additive)
        .with_shape(ParticleShape::Sphere)
        .with_spread(Vec3::new(0.45, 0.12, 0.45))
        .with_velocity(Vec3::new(0.0, 0.55, 0.0))
        .with_velocity_jitter(Vec3::new(0.08, 0.15, 0.08))
        .with_lifetime(2.0)
        .with_size(0.085)
        .with_size_variation(0.6)
        .with_size_over_life(SizeOverLife::Shrink)
        .with_color(pale)
        .with_secondary_color(light)
        .with_emissive_intensity(7.0)
        .with_turbulence(0.6)
        .with_drag(0.3)
}
