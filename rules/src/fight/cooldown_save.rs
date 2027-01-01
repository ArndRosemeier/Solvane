//! Saves use wall time, the running fight uses simulation time.
use super::{Fight, UnitId};
use std::collections::BTreeMap;

impl Fight<'_> {
    pub fn saved_cooldowns(&self, id: UnitId, now: u64) -> BTreeMap<String, u64> {
        let u = &self.units[id];
        u.sheet
            .abilities
            .iter()
            .filter(|a| a.effects.persistent_cooldown)
            .filter_map(|a| {
                let left = u.cooldown_left(&a.id, self.t);
                (left > 0.).then(|| (a.id.clone(), now.saturating_add(left.ceil() as u64)))
            })
            .collect()
    }

    pub fn restore_cooldowns(&mut self, id: UnitId, saved: &BTreeMap<String, u64>, now: u64) {
        let u = &mut self.units[id];
        for a in &u.sheet.abilities {
            if !a.effects.persistent_cooldown {
                continue;
            }
            let Some(until) = saved.get(&a.id) else {
                continue;
            };
            let left = (until.saturating_sub(now) as f32).min(a.cooldown);
            if left > 0. {
                let ready = u.ready_at.entry(a.id.clone()).or_default();
                *ready = ready.max(self.t + left);
            }
        }
    }
}
