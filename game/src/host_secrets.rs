//! What dungeons hide ([`Secret`]): who has noticed what, and the walls that give way to whoever
//! leans on them. Noticing is each player's own, kept with the character among what they
//! discovered; what was opened is open for everybody. A false wall and a loose stone look like the
//! wall round them to whoever has not noticed them, and a click there finds nothing: it takes
//! cunning, or leaning on the wall.
//!
//! The small ones: something behind a loose stone, or under the bottom of a chest that has been
//! emptied; words on a wall; a wire that gives away whoever walks through it. Seeing a wire saves
//! nobody from it: one jumps over it, or cuts it.
use super::*;
use solvane_areas::dungeon::{Hides, Secret, Thing, WRITING_UP_M};
use solvane_rules::perception::Apparent;
use solvane_rules::UnitId;

/// How often it is looked who sees what (ticks).
const EVERY_TICKS: u64 = 5;
/// No secret shows from farther than this, however sharp the eyes (m).
const FARTHEST_M: f32 = 30.;
/// Whoever presses against a false wall for so long leans on it (s).
const LEANS_S: f32 = 0.5;
/// An ordinary thing is tried from at most so far off its middle (m), and not more often than this.
const TRIES_M: f32 = crate::host::LOOT_RANGE_M + 1.;
const TRIES_EVERY_TICKS: u64 = 12;
/// How far (m) from a secret they noticed people still glance at it.
const GLANCES_M: f32 = 12.;
/// Whoever is so near a tripwire is watched (m): more than half as wide as the widest one.
const NEAR_WIRE_M: f32 = 7.;

/// What a place hides, and who leans on it just now.
#[derive(Default)]
pub(super) struct Hidden {
    by_id: BTreeMap<String, Secret>,
    /// When each last tried an ordinary thing.
    tried: BTreeMap<PlayerId, u64>,
    /// Since when, or `None` for whoever stood there when it last moved: they have to step back
    /// first, or it would turn to and fro.
    leaning: BTreeMap<PlayerId, (String, Option<u64>)>,
    /// Where whoever is near a tripwire stood a tick ago.
    was: BTreeMap<PlayerId, Pos>,
}

impl Mechanism {
    /// Something small that somebody hid, worked from `at`; `name` is what is written there. (A
    /// false wall is a door.)
    pub(crate) fn hidden(id: &str, at: Pos, is: Hides, label: &str, name: &str) -> Self {
        let action = match is {
            Hides::Writing => {
                return Self::key_source(id, at, label, name).displayed_at(Vec3::from_array(at) + Vec3::Y * WRITING_UP_M);
            }
            Hides::Tripwire | Hides::Pit | Hides::Snare | Hides::Web | Hides::Wall => Action::Tripwire { label: label.into() },
            Hides::Stone | Hides::Bottom => return Self::treasure(id, at, label.to_owned()),
        };
        Self { id: id.into(), at, action }
    }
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
        let Some(secret) = self.mechanisms.hidden.by_id.get(id) else { return false };
        !self.mechanism_open(id) && !self.noticed(who, id) && !(secret.is == Hides::Web && self.dusted(id))
    }

    /// Whether `id` looks no different from the wall it is in to `who`.
    pub(in crate::host) fn looks_like_wall(&self, who: PlayerId, id: &str) -> bool {
        self.mechanisms.hidden.by_id.get(id).is_some_and(|s| matches!(s.is, Hides::Wall | Hides::Stone)) && self.hides(who, id)
    }

    /// The shut false wall `id`.
    fn shut_wall(&self, id: &str) -> Option<&Secret> {
        self.mechanisms.hidden.by_id.get(id).filter(|s| s.is == Hides::Wall && !self.mechanism_open(id))
    }

    /// Where whoever stands at `feet` lays a hand on `m`: on a shut false wall, whatever is nearest of it.
    pub(in crate::host) fn handle_of(&self, m: &Mechanism, feet: Pos) -> Pos {
        self.shut_wall(&m.id).map_or_else(|| m.handle(feet), |s| s.nearest(feet))
    }

    /// Metres from a click at `point` to `m`.
    pub(in crate::host) fn click_off(&self, m: &Mechanism, point: Pos, feet: Pos) -> f32 {
        let off = |s: &Secret| Vec3::from_array(s.nearest(point)).distance(Vec3::from_array(point));
        self.shut_wall(&m.id).map_or_else(|| m.click_distance(point, feet), off)
    }

    pub(in crate::host) fn is_secret(&self, id: &str) -> bool {
        self.mechanisms.hidden.by_id.contains_key(id)
    }

    /// The chest that `id` lies under the bottom of.
    pub(in crate::host) fn lies_under(&self, id: &str) -> Option<&String> {
        self.mechanisms.hidden.by_id.get(id)?.within.as_ref()
    }

    /// What a hand put into the cache `id` finds: once that is empty, whatever lies under its bottom.
    pub(in crate::host) fn next_in(&self, id: &str) -> String {
        let under = || self.mechanisms.hidden.by_id.values().find(|s| s.within.as_deref() == Some(id) && !self.mechanism_open(&s.id));
        self.mechanism_open(id).then(under).flatten().map_or(id, |s| &s.id).to_owned()
    }

    /// Whether `secret` can be seen and used at all now: a false bottom only in an empty chest.
    fn in_view(&self, secret: &Secret) -> bool {
        secret.within.as_ref().is_none_or(|chest| self.mechanism_open(chest))
    }

    /// The secrets within `far` metres of `feet`.
    fn secrets_near(&self, feet: Pos, far: f32) -> impl Iterator<Item = &Secret> {
        self.mechanisms.hidden.by_id.values().filter(move |s| interaction_distance(feet, s.at) <= far)
    }

    /// The covered pits, the snares and the webs within `far` m of `who`: id, what it is, where, and from how far `who` notices it.
    pub fn traps_near(&self, who: PlayerId, far: f32) -> Vec<(&str, Hides, Pos, f32)> {
        let Some(p) = self.players.get(&who) else { return vec![] };
        self.secrets_near(p.feet, far)
            .filter(|s| s.is.in_the_open() && !self.mechanism_open(&s.id))
            .filter_map(|s| Some((s.id.as_str(), s.is, s.at, self.notices_m(who, s.distance_m, Apparent::Trap)?)))
            .collect()
    }

    /// Whether whoever stands at `feet` has the face of `secret` before them.
    fn faces(&self, feet: Pos, secret: &Secret) -> bool {
        self.mechanisms.space.sees(feet, secret.before(feet, 0.4))
    }

    /// Where `unit` turns its head: a secret near it that it has noticed and that is shut.
    pub fn glance(&self, unit: UnitId) -> Option<Pos> {
        let (who, p) = self.players.iter().find(|(_, p)| p.unit == unit)?;
        let near = self.secrets_near(p.feet, GLANCES_M).filter(|s| !self.mechanism_open(&s.id) && self.in_view(s) && self.noticed(*who, &s.id) && self.faces(p.feet, s));
        let nearest = near.min_by(|a, b| interaction_distance(p.feet, a.at).total_cmp(&interaction_distance(p.feet, b.at)))?;
        Some(nearest.catches_eye(p.feet))
    }

    /// `who` tries an ordinary thing with its foot at `at`. It gives a little, whatever it is, and
    /// here and there a false wall opens.
    pub(in crate::host) fn try_thing(&mut self, who: PlayerId, thing: Thing, at: Pos) {
        if self.mirror {
            return;
        }
        let tried = self.players.get(&who).ok_or(Refused::UnknownPlayer).and_then(|p| {
            if p.dead_since.is_some() || !self.fight.unit(p.unit).alive() {
                return Err(Refused::Dead);
            }
            // (A far place that is no number is too far, too.)
            if interaction_distance(p.feet, at) <= TRIES_M { Ok(()) } else { Err(Refused::TooFar) }
        });
        if let Err(why) = tried {
            return self.emit(Event::Refused { who, why });
        }
        let ready = self.mechanisms.hidden.tried.get(&who).is_none_or(|t| self.tick >= *t + TRIES_EVERY_TICKS);
        if !ready {
            return;
        }
        self.mechanisms.hidden.tried.insert(who, self.tick);
        self.emit(Event::Tried { who, thing, at });
        let opens = self.mechanisms.hidden.by_id.values().find(|s| s.opened_by.is_some_and(|o| o.is(thing, at)));
        if let Some(id) = opens.map(|s| s.id.clone()).filter(|id| !self.mechanism_open(id)) {
            self.knows_secret(who, &id);
            self.work_door(who, &id);
        }
    }

    /// `who` knows of the secret `id` from now on.
    fn knows_secret(&mut self, who: PlayerId, id: &str) {
        if let Some(p) = self.players.get_mut(&who) {
            p.kit.discovered.insert(Secret::mark(id));
        }
    }

    /// Who notices what, and who leans on what.
    pub(in crate::host) fn secrets_tick(&mut self) {
        if self.mirror || self.mechanisms.hidden.by_id.is_empty() {
            return;
        }
        self.wires_tick();
        if !self.tick.is_multiple_of(EVERY_TICKS) {
            return;
        }
        let (mut seen, mut pressed) = (vec![], vec![]);
        for (&who, p) in self.players.iter().filter(|(who, p)| p.dead_since.is_none() && !self.is_companion(**who)) {
            for s in self.secrets_near(p.feet, FARTHEST_M) {
                let d = interaction_distance(p.feet, s.before(p.feet, 0.));
                // (From inside, a passage that ends at a wall says enough.)
                let inside = || Frame::new(s.at, s.yaw_deg).to_own(p.feet)[1] < 0.;
                let what = match s.is {
                    Hides::Tripwire | Hides::Pit | Hides::Snare | Hides::Web => Apparent::Trap,
                    Hides::Stone => Apparent::Unseen,
                    Hides::Wall if !inside() => Apparent::Unseen,
                    Hides::Wall | Hides::Bottom | Hides::Writing => Apparent::Secret,
                };
                let sees = || self.in_view(s) && self.notices_m(who, s.distance_m, what).is_some_and(|far| d <= far) && self.faces(p.feet, s);
                if self.hides(who, &s.id) && sees() {
                    seen.push((who, Secret::mark(&s.id)));
                }
                if s.pressed(p.feet) {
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
                self.knows_secret(who, &id);
                self.work_door(who, &id);
            }
        }
    }

    /// Who walks through a wire: it is gone, and somebody has heard it. (Companions step where
    /// the player stepped, and whoever lives there knows it.)
    fn wires_tick(&mut self) {
        let was = std::mem::take(&mut self.mechanisms.hidden.was);
        let (mut near, mut tripped) = (BTreeMap::new(), vec![]);
        for (&who, p) in self.players.iter().filter(|(who, p)| p.dead_since.is_none() && !self.is_companion(**who)) {
            for s in self.secrets_near(p.feet, NEAR_WIRE_M).filter(|s| s.is == Hides::Tripwire && !self.mechanism_open(&s.id)) {
                near.insert(who, p.feet);
                if was.get(&who).is_some_and(|from| s.trips(*from, p.feet)) {
                    tripped.push((p.unit, s.id.clone(), s.at));
                }
            }
        }
        self.mechanisms.hidden.was = near;
        for (unit, id, at) in tripped {
            self.restore_fixtures(&[id]);
            self.raise_alarm(at, unit);
        }
    }
}

#[cfg(test)]
#[path = "host_secrets/tests.rs"]
mod tests;
