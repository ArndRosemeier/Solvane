//! The HUD demo (`SOLVANE_DEMO=hud`): everything the play screen's HUD can
//! show, in a short verify run. Three companions join the host (a dwarf
//! cleric, an elf ranger, a human wizard; no bodies, they stand where they
//! joined), three Redjaws stand a few metres ahead, the player targets one,
//! tabs along them and fights; a companion targets another Redjaw (the
//! party's target ring), another burns the player's (its debuff row). Checks that the HUD had what it draws.

use crate::host::{Host, Kit};
use crate::intent::{Intent, PlayerId};
use crate::view;
use engine::prelude::*;
use solvane_base::flat;
use solvane_rules::UnitId;

/// The companions: name, people, class, level.
const PARTY: [(&str, &str, &str, u32); 3] = [
    ("Brannoc", "dwarf", "cleric", 10),
    ("Aelith", "elf", "ranger", 9),
    ("Imani", "human", "wizard", 10),
];

/// The ranger's damage over time on the player's foe.
const DOT: &str = "flame_fletched_shot";

/// The foes: creature, metres ahead, metres to the side.
const FOES: [(&str, f32, f32); 3] = [
    ("redjaw_scout", 7.0, 0.0),
    ("redjaw_bone_cackler", 9.0, 3.5),
    ("redjaw_pup", 6.5, -3.0),
];

#[derive(Default)]
pub struct HudCheck {
    started: bool,
    foes: Vec<UnitId>,
    companions: Vec<PlayerId>,
    tabbed: usize,
    used: usize,
    joined_at: Option<f32>,
    orders_opened: bool,
    /// What the HUD had at some point.
    pub saw_party: bool,
    pub saw_target: bool,
    pub saw_pointer_turn: bool,
    pub saw_in_combat: bool,
    pub saw_debuffs: bool,
}

impl HudCheck {
    /// The demo's intents for this frame (`now` in seconds).
    pub fn step(
        &mut self,
        host: &mut Host,
        who: PlayerId,
        slots: &[String],
        now: f32,
    ) -> Vec<Intent> {
        let mut out = vec![];
        let Some(p) = host.player(who).cloned() else {
            return out;
        };
        if !self.started && now > 2.0 {
            self.started = true;
            self.joined_at = Some(now);
            let [sin, cos] = flat::toward(p.yaw_deg);
            let (ahead, side) = ([sin, cos], [cos, -sin]);
            for (i, (name, people, class, level)) in PARTY.iter().enumerate() {
                let back = -1.5 - i as f32;
                let at = [
                    p.feet[0] + ahead[0] * back,
                    p.feet[1],
                    p.feet[2] + ahead[1] * back,
                ];
                let kit = Kit::new(*class, *people, *level);
                match host.join_as(*name, kit, at, p.yaw_deg) {
                    Ok(c) => {
                        // Local companions: their frames offer orders (companion_ui.rs).
                        host.mark_companion(c);
                        self.companions.push(c);
                    }
                    Err(e) => crate::glog!("solvane: hud demo: {name} could not join: {e}"),
                }
            }
            for (creature, a, s) in FOES {
                let at = [
                    p.feet[0] + ahead[0] * a + side[0] * s,
                    p.feet[1],
                    p.feet[2] + ahead[1] * a + side[1] * s,
                ];
                match host.spawn_mob(creature, p.kit.level, at, p.yaw_deg + 180.0, usize::MAX, 0) {
                    Ok(u) => self.foes.push(u),
                    Err(e) => crate::glog!("solvane: hud demo: no {creature}: {e}"),
                }
            }
            out.push(Intent::TabTarget);
        }
        // Tab along the foes once a second for a few seconds, then fight.
        if self.started && self.tabbed < 3 && now > 3.5 + self.tabbed as f32 {
            self.tabbed += 1;
            out.push(Intent::TabTarget);
        }
        if self.tabbed >= 3 && self.used == 0 {
            self.used = 1;
            // Fight the scout ahead (tabbing can land on one of its camp far
            // off), and a companion takes another foe: the party's ring.
            let mine = self.foes.first().copied();
            if let Some(m) = mine {
                out.push(Intent::Target(Some(m as u32)));
            }
            let other = self.foes.iter().copied().find(|f| Some(*f) != mine);
            if let (Some(c), Some(f)) = (self.companions.first().copied(), other) {
                host.apply_intent(c, Intent::Target(Some(f as u32)));
            }
            // The ranger burns the player's foe: a damage over time under
            // its health bar (cast again, in case it was resisted).
            if let (Some(c), Some(m)) = (self.companions.get(1).copied(), mine) {
                host.apply_intent(c, Intent::Target(Some(m as u32)));
                host.apply_intent(c, Intent::UseAbility(DOT.into()));
            }
            out.push(Intent::AutoAttack(true));
            if let Some(a) = slots.first() {
                out.push(Intent::UseAbility(a.clone()));
            }
        }
        if self.used > 0 && now > 8.0 + self.used as f32 * 2.0 {
            if let Some(c) = self.companions.get(1).copied() {
                host.apply_intent(c, Intent::UseAbility(DOT.into()));
            }
            if let Some(a) = slots.get(self.used % slots.len().max(1)) {
                out.push(Intent::UseAbility(a.clone()));
            }
            self.used += 1;
        }
        out
    }

    /// Notes what the HUD would show and checks it at the end.
    /// The companions have joined (their frames are on the HUD).
    pub fn joined(&self) -> bool {
        !self.companions.is_empty()
    }

    /// True once, a few seconds after the companions joined: open the first
    /// one's orders panel for the shot (companion_ui.rs).
    pub fn orders_due(&mut self, now: f32) -> bool {
        let due = !self.orders_opened && self.joined_at.is_some_and(|t| now >= t + 3.0);
        self.orders_opened |= due;
        due
    }

    pub fn check(&mut self, world: &mut World, host: &Host, who: PlayerId, now: f32) {
        self.saw_party |= view::party(host, who).len() == PARTY.len();
        if let Some(v) = view::combat(host, who) {
            self.saw_in_combat |= v.in_combat;
            if let Some(t) = &v.target {
                self.saw_target |= self.foes.contains(&t.unit);
                self.saw_pointer_turn |= t.toward_deg.is_some_and(|d| d.abs() > 1.0);
                self.saw_debuffs |= t.debuffs.iter().any(|d| d.dot);
            }
        }
        world.report("hud party frames", view::party(host, who).len());
        if now > 9.0 {
            world.check("the HUD shows the three companions", self.saw_party);
            world.check("the HUD targeted a Redjaw", self.saw_target);
            world.check(
                "the target's pointer turned away from straight ahead",
                self.saw_pointer_turn,
            );
            world.check("the HUD went into combat", self.saw_in_combat);
        }
        if now > 11.0 {
            world.check(
                "a damage over time showed under the target",
                self.saw_debuffs,
            );
        }
    }
}
