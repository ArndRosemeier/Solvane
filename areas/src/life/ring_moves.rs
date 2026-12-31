//! The groups of a start town's outer bands move on: each has a second home in
//! its band and changes between the two every few days (`stays_days` of a band
//! in `starter_rings.json`). It is a [`HeldPlace`] like any other, with one of
//! two camps out at a time, so as many are there as before and of the same
//! kinds. Where the land is too full for that, two groups of different kinds
//! change homes with each other. Those right outside the gate stay.

use super::*;
use crate::life::holders::HeldBy;

/// Where a band begins and ends, metres from the town's middle.
type Between = [f32; 2];

impl StartRing<'_> {
    /// How far its groups stand from each other at least.
    pub(super) fn gap_m(&self) -> f32 {
        self.ring.gap_m.unwrap_or(self.st.gap_m)
    }

    /// The level of a group `r` metres out in `band`: it rises evenly across it.
    pub(super) fn level_at(band: &RingBand, [inner, outer]: Between, r: f32) -> u32 {
        let t = ((r - inner) / (outer - inner)).clamp(0.0, 0.999);
        let span = band.levels[1] - band.levels[0] + 1;
        band.levels[0] + (t * span as f32) as u32
    }

    /// Whether a group's walk leads far past the rim, or off the ground the gate reaches.
    pub(super) fn strays(&self, c: &PlannedCamp, reach: &Reach) -> bool {
        c.patrol.as_ref().is_some_and(|(walk, _)| {
            walk.iter().any(|q| {
                let w = [c.at[0] + q[0], c.at[1] + q[1]];
                dist(w, self.place.at) > self.rim() || !reach.reached(w)
            })
        })
    }

    /// Gives each group of the bands that move on a second home, and adds it to `out`.
    pub(super) fn second_homes(
        &self,
        continent: &Continent,
        life: &LifeData,
        levels: LevelsOf,
        seed: u64,
        reach: &Reach,
        others: &[Standing],
        out: &mut Vec<PlannedCamp>,
    ) -> Vec<HeldPlace> {
        let mut places = vec![];
        let mut inner = self.from();
        for band in &self.st.bands {
            let between = [inner, self.from() + band.to_m];
            inner = between[1];
            let Some(stays) = band.stays_days else { continue };
            let mut stuck = vec![];
            for first in 0..out.len() {
                let far = dist(out[first].at, self.place.at);
                if out[first].window.is_some() || !(between[0]..between[1]).contains(&far) {
                    continue;
                }
                let Some(second) = self.second_home(continent, life, levels, seed, reach, others, out, first, (band, between)) else {
                    stuck.push(first);
                    continue;
                };
                places.push(two_homes(&[&out[first]], &[&second], stays));
                out.push(second);
            }
            while let Some(a) = stuck.pop() {
                let swap = (0..stuck.len()).rev().find_map(|k| {
                    let b = stuck[k];
                    let [to_b, to_a] = [(a, b), (b, a)].map(|(who, to)| self.in_place_of(continent, life, levels, seed, reach, out, who, to));
                    Some((k, to_b?, to_a?))
                });
                if let Some((k, to_b, to_a)) = swap {
                    let b = stuck.remove(k);
                    places.push(two_homes(&[&out[a], &out[b]], &[&to_b, &to_a], stays));
                    out.extend([to_b, to_a]);
                }
            }
        }
        places
    }

    /// The same group elsewhere in its band, where the land is of its level.
    #[allow(clippy::too_many_arguments)]
    fn second_home(
        &self,
        continent: &Continent,
        life: &LifeData,
        levels: LevelsOf,
        seed: u64,
        reach: &Reach,
        others: &[Standing],
        out: &[PlannedCamp],
        first: usize,
        (band, [inner, outer]): (&RingBand, Between),
    ) -> Option<PlannedCamp> {
        const TRIES: usize = 2000; // most fail at the cheap first question, the level
        let old = &out[first];
        let ri = continent.region_index(old.at[0], old.at[1]);
        // Who is out by day may have a home where somebody else has the night.
        let half = |c: &PlannedCamp| ["day", "night"].into_iter().position(|h| c.active == [h]);
        let meets = |c: &&PlannedCamp| half(c).zip(half(old)).is_none_or(|(a, b)| a == b);
        // Not all homes are lived in at once, so the second ones may lie closer than a town's own `gap_m`.
        let homes = || out.iter().filter(meets).map(|c| c.at);
        let mut rng = Rng::new(hash3(seed, self.ti as i64, 0x5EC0 + first as i64));
        (0..TRIES).find_map(|_| {
            let a = rng.f32() * std::f32::consts::TAU;
            let r = (inner * inner + (outer * outer - inner * inner) * rng.f32()).sqrt();
            let p = [self.place.at[0] + r * a.sin(), self.place.at[1] + r * a.cos()];
            let tough = old.level + self.st.tougher.levels;
            if Self::level_at(band, [inner, outer], r) != old.level
                || continent.region_index(p[0], p[1]) != ri
                || !self.open(continent, reach, p, self.st.gap_m, others, homes())
                || others.iter().any(|o| o.top >= Some(tough) && dist(o.at, p) < self.st.tougher.gap_m)
            {
                return None;
            }
            self.moved(continent, life, levels, hash3(seed, first as i64, (r * 100.0) as i64), reach, old, first, p)
        })
    }

    /// The group `who` where the group `to` lives: another kind, of the same
    /// level and hours, and far enough off that one notices.
    #[allow(clippy::too_many_arguments)]
    fn in_place_of(
        &self,
        continent: &Continent,
        life: &LifeData,
        levels: LevelsOf,
        seed: u64,
        reach: &Reach,
        out: &[PlannedCamp],
        who: usize,
        to: usize,
    ) -> Option<PlannedCamp> {
        const FAR_M: f32 = 120.0;
        const ROUNDS: i64 = 8;
        let (old, there) = (&out[who], &out[to]);
        let suits = old.recipe != there.recipe && old.level == there.level && old.active == there.active && dist(old.at, there.at) >= FAR_M;
        let round = |n| self.moved(continent, life, levels, hash3(seed, who as i64, 0x5A00 + n), reach, old, who, there.at);
        suits.then(|| (0..ROUNDS).find_map(round)).flatten()
    }

    /// The same group `old`, the `n`th of the ring, with its home at `p`.
    #[allow(clippy::too_many_arguments)]
    fn moved(
        &self,
        continent: &Continent,
        life: &LifeData,
        levels: LevelsOf,
        seed: u64,
        reach: &Reach,
        old: &PlannedCamp,
        n: usize,
        p: P2,
    ) -> Option<PlannedCamp> {
        let keep = Some((self.place.at, self.from()));
        let ri = continent.region_index(p[0], p[1]);
        let region = &continent.map.regions[ri];
        let recipe = &life.recipes[&old.recipe];
        let mut c = make(continent, self.field, recipe, region, ri, n, p, old.level, seed, levels, Some(self.town), keep)?;
        if self.strays(&c, reach) || c.mobs.len() < old.mobs.len() {
            return None;
        }
        c.mobs.truncate(old.mobs.len());
        for (m, was) in c.mobs.iter_mut().zip(&old.mobs) {
            m.creature.clone_from(&was.creature);
            m.level = old.level;
        }
        c.id = format!("{}_b", old.id);
        c.starter = true;
        c.active.clone_from(&old.active);
        Some(c)
    }

    /// Whether a group may live at `p`: open ground the gate reaches, `gap` metres clear of all others.
    pub(super) fn open(&self, continent: &Continent, reach: &Reach, p: P2, gap: f32, others: &[Standing], mut homes: impl Iterator<Item = P2>) -> bool {
        !others.iter().any(|o| dist(o.at, p) < gap)
            && !homes.any(|at| dist(at, p) < gap)
            && reach.reached(p)
            && ground_ok(continent, p, Some(self.town), rules::PACK_SLOPE)
    }
}

/// The groups `first` and the same ones at their other homes, in turn.
fn two_homes(first: &[&PlannedCamp], other: &[&PlannedCamp], stays: u64) -> HeldPlace {
    let by = |camps: &[&PlannedCamp], own| HeldBy {
        camps: camps.iter().map(|c| c.id.clone()).collect(),
        own,
        creatures: camps.iter().flat_map(|c| &c.mobs).map(|m| m.creature.clone()).collect(),
        weight: 1.0,
        active: camps[0].active.clone(),
        stands: camps.iter().map(|c| c.at).collect(),
        sign: None,
    };
    HeldPlace {
        id: first[0].id.clone(),
        region: first[0].region.clone(),
        at: first[0].at,
        who: vec![by(first, true), by(other, false)],
        empty: 0.0,
        stays_days: Some(stays),
    }
}
