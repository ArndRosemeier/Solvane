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
use solvane_rules::fight::{FightEvent, UnitId};
use solvane_rules::inventory::coin_text;

use crate::host::{Event, Host, Refused, Stamped, LOOT_RANGE_M, TICK_HZ};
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
    // Mutate only via LootClick::on_event. A receipt belongs to one player and one death.
    receipts: BTreeMap<UnitId, Receipt>,
    glints: BTreeMap<UnitId, (EmitterId, Option<Rarity>)>,
}

struct Receipt {
    recipient: PlayerId,
    dead_since: f32,
    coin: u64,
}

fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// How far `who` stands from the body of `corpse`.
fn distance(host: &Host, who: PlayerId, corpse: UnitId) -> Option<f32> {
    Some(flat(host.player(who)?.feet, host.mob(corpse)?.feet))
}

impl LootClick {
    /// The host pays coin at death. Taking items or receiving quest goods
    /// later also emits Looted, with zero coin. Neither erases a payment.
    pub fn on_event(&mut self, e: &Stamped, who: PlayerId) {
        match &e.event {
            Event::Looted {
                who: recipient,
                corpse,
                coin,
                ..
            } if *recipient == who && *coin > 0 => {
                self.receipts.insert(
                    *corpse,
                    Receipt {
                        recipient: who,
                        dead_since: e.tick as f32 / TICK_HZ,
                        coin: *coin,
                    },
                );
            }
            Event::MobSpawned { unit }
            | Event::MobGone { unit }
            | Event::Fight(FightEvent::Died { unit, .. }) => {
                self.receipts.remove(unit);
            }
            Event::Joined { who: seat, .. } if *seat == who => self.receipts.clear(),
            _ => {}
        }
    }

    fn no_pile(
        &self,
        who: PlayerId,
        unit: UnitId,
        dead_since: Option<f32>,
        name: &str,
        claimed: bool,
    ) -> Clicked {
        // A fresh snapshot can skip the respawn events for a reused unit.
        if let Some(r) = self
            .receipts
            .get(&unit)
            .filter(|r| r.recipient == who && Some(r.dead_since) == dead_since)
        {
            return Clicked::Said(format!(
                "You automatically collected {} from {name}",
                coin_text(r.coin)
            ));
        }
        if claimed {
            return Clicked::Said(Refused::NotYours.message().into());
        }
        Clicked::Said(format!("There is nothing left to loot on {name}"))
    }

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
        let mut piles = host.corpses().filter(|(u, _)| *u == unit).peekable();
        let claimed = piles.peek().is_some();
        if !piles.any(|(_, c)| c.owner == who) {
            return self.no_pile(
                who,
                unit,
                host.mob(unit).and_then(|m| m.dead_since),
                host.unit_name(unit),
                claimed,
            );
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

#[cfg(test)]
mod tests {
    use super::*;

    const ME: PlayerId = PlayerId(0);
    const FRIEND: PlayerId = PlayerId(1);
    const BODY: UnitId = 7;

    fn looted(who: PlayerId, coin: u64) -> Stamped {
        Stamped {
            tick: 23,
            event: Event::Looted {
                who,
                corpse: BODY,
                coin,
                things: if coin == 0 {
                    vec!["Quest token".into()]
                } else {
                    vec![]
                },
            },
        }
    }

    #[test]
    fn only_the_paid_player_sees_the_coin_receipt_after_looting() {
        let mut click = LootClick::default();
        let death = Some(23. / TICK_HZ);
        let empty = Clicked::Said("There is nothing left to loot on Scout".into());
        let reply =
            |click: &LootClick, who, claimed| click.no_pile(who, BODY, death, "Scout", claimed);
        assert_eq!(reply(&click, ME, false), empty);
        click.on_event(&looted(FRIEND, 102), ME);
        click.on_event(&looted(ME, 0), ME);
        assert_eq!(reply(&click, ME, false), empty);
        assert_eq!(
            reply(&click, ME, true),
            Clicked::Said(Refused::NotYours.message().into())
        );

        click.on_event(&looted(ME, 102), ME);
        click.on_event(&looted(FRIEND, 400), ME);
        click.on_event(&looted(ME, 0), ME);
        let paid =
            Clicked::Said("You automatically collected 1 silver · 2 copper from Scout".into());
        // A friend's personal pile can outlast ours.
        assert_eq!(reply(&click, ME, true), paid);
        click.on_event(
            &Stamped {
                tick: 25,
                event: Event::LootEmpty { corpse: BODY },
            },
            ME,
        );
        assert_eq!(reply(&click, ME, false), paid);
        assert_eq!(reply(&click, FRIEND, false), empty);
    }

    #[test]
    fn a_reused_unit_never_inherits_a_purse() {
        let mut click = LootClick::default();
        let reply = |click: &LootClick, tick: f32| {
            click.no_pile(ME, BODY, Some(tick / TICK_HZ), "Scout", false)
        };
        let empty = Clicked::Said("There is nothing left to loot on Scout".into());
        for event in [
            Event::MobGone { unit: BODY },
            Event::MobSpawned { unit: BODY },
            Event::Fight(FightEvent::Died {
                unit: BODY,
                killer: 1,
            }),
            Event::Joined {
                who: ME,
                name: "New player".into(),
            },
        ] {
            click.on_event(&looted(ME, 90), ME);
            assert_ne!(reply(&click, 23.), empty);
            // A snapshot can replace this body without any intermediate event.
            assert_eq!(reply(&click, 55.), empty);
            click.on_event(&Stamped { tick: 54, event }, ME);
            assert_eq!(reply(&click, 23.), empty);
        }
    }
}
