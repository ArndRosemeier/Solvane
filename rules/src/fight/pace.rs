//! How fast a unit runs before slows and haste, and a sprinter's breath.

use super::{Fight, Side, UnitId};

impl Fight<'_> {
    pub(super) fn own_speed(&self, id: UnitId) -> f32 {
        let u = &self.units[id];
        let pace = match self.rushing(id) {
            Some(s) => s.mps,
            None => u.sheet.move_speed,
        };
        // Charmed, it keeps up with whom it follows.
        if u.charmed.is_some() { pace.max(self.rules.combat.run_speed) } else { pace }
    }

    /// The rush it is in: after a foe it cannot reach yet, and with breath for it.
    fn rushing(&self, id: UnitId) -> Option<crate::pace::Sprint> {
        let u = &self.units[id];
        let sprint = u.sheet.pace.and_then(|p| p.sprint)?;
        let foe = u.target.filter(|_| u.engaged && u.side == Side::Mobs)?;
        (u.breath.fresh(self.t) && self.gap(id, foe) > u.sheet.reach).then_some(sprint)
    }

    /// Spends a sprinter's breath while it rushes.
    pub(super) fn breathe(&mut self, id: UnitId) {
        if let Some(sprint) = self.rushing(id) {
            let (now, dt) = (self.t, self.dt);
            self.units[id].breath.spend(&sprint, now, dt);
        }
    }
}
