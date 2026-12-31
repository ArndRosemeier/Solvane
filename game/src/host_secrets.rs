//! What dungeons hide ([`Secret`]): who has noticed what, and the walls that give way to whoever
//! leans on them. Noticing is each player's own, kept with the character among what they
//! discovered; what was opened is open for everybody. Noticing only turns the head and names the
//! thing: whoever sees the clue by their own eyes can lean, or click, at once.
use super::*;
use solvane_areas::dungeon::{Secret, FALSE_WALL_M};
use solvane_rules::perception::Apparent;
use solvane_rules::UnitId;

/// How often it is looked who sees what (ticks).
const EVERY_TICKS: u64 = 5;
/// No secret shows from farther than this, however sharp the eyes (m).
const FARTHEST_M: f32 = 30.;
/// Whoever presses against a false wall for so long leans on it (s).
const LEANS_S: f32 = 0.5;
/// Feet so near to its face press against it: a body and a little (m).
const PRESSED_M: f32 = 0.5;
/// How far (m) from a secret they noticed people still glance at it.
const GLANCES_M: f32 = 12.;

/// What a place hides, and who leans on it just now.
#[derive(Default)]
pub(super) struct Hidden {
    by_id: BTreeMap<String, Secret>,
    /// Since when, or `None` for whoever stood there when it last moved: they have to step back
    /// first, or it would turn to and fro.
    leaning: BTreeMap<PlayerId, (String, Option<u64>)>,
}

impl Host {
    pub(crate) fn install_secret(&mut self, secret: Secret) {
        self.mechanisms.hidden.by_id.insert(secret.id.clone(), secret);
    }

    /// Whether `who` has noticed the secret `id`.
    pub fn noticed(&self, who: PlayerId, id: &str) -> bool {
        self.players.get(&who).is_some_and(|p| p.kit.discovered.contains(&Secret::mark(id)))
    }

    /// Whether the fixture `id` is a secret that is still shut and that `who` has not noticed: no
    /// prompt and no pointer may tell of it.
    pub fn hides(&self, who: PlayerId, id: &str) -> bool {
        self.mechanisms.hidden.by_id.contains_key(id) && !self.mechanism_open(id) && !self.noticed(who, id)
    }

    /// The secrets within `far` metres of `feet`.
    fn secrets_near(&self, feet: Pos, far: f32) -> impl Iterator<Item = &Secret> {
        self.mechanisms.hidden.by_id.values().filter(move |s| interaction_distance(feet, s.at) <= far)
    }

    /// Whether whoever stands at `feet` has the face of `secret` before them.
    fn faces(&self, feet: Pos, secret: &Secret) -> bool {
        self.mechanisms.space.sees(feet, secret.before(feet, 0.4))
    }

    /// Where `unit` turns its head: a secret near it that it has noticed and that is shut.
    pub fn glance(&self, unit: UnitId) -> Option<Pos> {
        let (who, p) = self.players.iter().find(|(_, p)| p.unit == unit)?;
        let near = self.secrets_near(p.feet, GLANCES_M).filter(|s| !self.mechanism_open(&s.id) && self.noticed(*who, &s.id) && self.faces(p.feet, s));
        let nearest = near.min_by(|a, b| interaction_distance(p.feet, a.at).total_cmp(&interaction_distance(p.feet, b.at)))?;
        Some(nearest.catches_eye(p.feet))
    }

    /// Who notices what, and who leans on what.
    pub(in crate::host) fn secrets_tick(&mut self) {
        if self.mirror || self.mechanisms.hidden.by_id.is_empty() || !self.tick.is_multiple_of(EVERY_TICKS) {
            return;
        }
        let (mut seen, mut pressed) = (vec![], vec![]);
        for (&who, p) in self.players.iter().filter(|(who, p)| p.dead_since.is_none() && !self.is_companion(**who)) {
            for s in self.secrets_near(p.feet, FARTHEST_M) {
                let d = interaction_distance(p.feet, s.before(p.feet, 0.));
                let sees = || self.notices_m(who, s.distance_m, Apparent::Secret).is_some_and(|far| d <= far) && self.faces(p.feet, s);
                if self.hides(who, &s.id) && sees() {
                    seen.push((who, Secret::mark(&s.id)));
                }
                if self.mechanisms.by_id.get(&s.id).is_some_and(|m| m.pressed_by(p.feet)) {
                    pressed.push((who, s.id.clone()));
                }
            }
        }
        for (who, mark) in seen {
            self.players.get_mut(&who).expect("listed above").kit.discovered.insert(mark);
        }
        let now = self.tick;
        self.mechanisms.hidden.leaning.retain(|who, (id, _)| pressed.iter().any(|(w, i)| w == who && i == id));
        for (who, id) in pressed {
            let open = self.mechanism_open(&id);
            let since = &mut self.mechanisms.hidden.leaning.entry(who).or_insert_with(|| (id.clone(), Some(now))).1;
            if open {
                *since = None;
            } else if since.is_some_and(|since| (now - since) as f32 >= LEANS_S * crate::host::TICK_HZ) {
                *since = None;
                self.work_door(who, &id);
            }
        }
    }
}

impl Mechanism {
    /// Whether whoever stands at `feet` presses against this piece of false wall.
    fn pressed_by(&self, feet: Pos) -> bool {
        let Some(leaf) = self.leaf() else { return false };
        let [across, through] = Frame::new(leaf.at, leaf.yaw).to_own(feet);
        across.abs() <= leaf.width * 0.5
            && through.abs() <= FALSE_WALL_M * 0.5 + PRESSED_M
            && (-0.6..1.).contains(&(feet[1] - leaf.at[1]))
    }
}

#[cfg(test)]
#[path = "host_secrets/tests.rs"]
mod tests;
