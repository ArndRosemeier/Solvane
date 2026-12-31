//! The weather as the rules know it: worked out from the world's clock and the
//! place alone (`weather.rs`, `data/world/<continent>/weather.json`), so the
//! host and every guest have the same answer and nothing of it is sent but a
//! weather that the cheat menu forces.
//!
//! What it does: fog, rain and snow shorten the distance at which people and
//! enemies notice each other ([`solvane_rules::sky_sense`], `ai.json`
//! `weather`), and whoever comes with the fog or the rain (`active` in the
//! life tables) appears and leaves with it ([`Host::camp_out`]).

use super::Host;
use crate::intent::PlayerId;
use crate::weather::{evaluate_at, forced_fog_and_rain, under_rock, WeatherFile, WeatherOverride};
use engine::glam::Vec3;
use solvane_areas::continent::Continent;
use solvane_areas::times::{asks_the_sky, Sky};
use solvane_base::flat;
use solvane_rules::sky_sense::Weather;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Eyes are over the feet, m.
const EYES_M: f32 = 1.7;
/// A player's weather is looked at anew after so many metres, or so many seconds of the world's clock.
const ANEW_M: f32 = 24.;
const ANEW_S: f64 = 5.;
/// Whoever's time comes while a player is this near waits until nobody is.
const APPEARS_M: f32 = 60.;
/// Whoever's time is over goes past `OFF_HOURS_M`, or from here on behind everybody's back.
const LEAVES_M: f32 = 45.;
/// Behind somebody's back: so far round from where they look, degrees.
const BEHIND_DEG: f32 = 110.;

/// The weather of the world the host plays in. Without one the sky is fair, unless a weather is forced (tests on a bare field).
#[derive(Default)]
pub struct Skies {
    land: Option<(Arc<WeatherFile>, Arc<Continent>)>,
    forced: Option<WeatherOverride>,
    /// Round each player: where and when it was looked at, and what it was.
    round: BTreeMap<PlayerId, ([f32; 3], f64, Weather)>,
    waiting: Waiting,
}

/// Camps in reach whose time began while somebody stood too near, or has not come yet.
#[derive(Default)]
pub(super) struct Waiting(BTreeSet<usize>);

impl Waiting {
    /// Whether sleeping camp `c` may get up now, with the nearest player `near`
    /// away. Whose time begins while somebody stands there waits: nobody
    /// appears in front of a player's eyes.
    pub(super) fn may_appear(&mut self, c: usize, out: bool, near: f32) -> bool {
        if !out {
            self.0.insert(c);
            return false;
        }
        if self.0.contains(&c) && near < APPEARS_M {
            return false;
        }
        self.0.remove(&c);
        true
    }
}

impl Host {
    /// Gives the world its weather.
    pub fn install_weather(&mut self, file: Arc<WeatherFile>, land: Arc<Continent>) {
        self.skies.land = Some((file, land));
    }

    /// One weather everywhere (the cheat menu, `SOLVANE_WEATHER`), or the regions' own.
    pub fn force_weather(&mut self, forced: Option<WeatherOverride>) {
        if self.skies.forced != forced {
            self.skies.forced = forced;
            self.skies.round.clear();
        }
    }

    pub fn forced_weather(&self) -> Option<WeatherOverride> {
        self.skies.forced
    }

    /// The weather at `pos` now. Under rock and under a dome it is fair.
    pub fn weather_at(&self, pos: [f32; 3]) -> Weather {
        self.weather_then(pos, 0.0)
    }

    /// The same `hours_ago` hours of the world's clock.
    fn weather_then(&self, pos: [f32; 3], hours_ago: f32) -> Weather {
        let thickness = |fog: f32| self.rules.ai.weather.thickness(fog);
        let Some((file, land)) = &self.skies.land else {
            let [fog, rain] = self.skies.forced.map_or([0.0; 2], forced_fog_and_rain);
            return Weather { fog: thickness(fog), rain, snow: false };
        };
        let eye = Vec3::from_array(pos) + Vec3::Y * EYES_M;
        if under_rock(land, eye) || crate::towns::under_dome(land, eye) {
            return Weather::default();
        }
        let (hour, day) = crate::sky_clock::SkyClock::sky_of(&self.rules.world, self.clock_s);
        let now = evaluate_at(file, day * 24.0 + hour - hours_ago, land, pos[0], pos[2], self.skies.forced, false);
        let snowy = |r: usize| file.regions.get(&land.map.regions[r].biome).is_some_and(|c| c.snow);
        let share: f32 = land.regions_at(pos[0], pos[2]).iter().filter(|(r, _)| snowy(*r)).map(|(_, w)| w).sum();
        Weather { fog: thickness(now.sky.fog), rain: now.outdoor_rain, snow: share > 0.5 }
    }

    /// How many hours of the world's clock ago rain last washed over `pos`, up
    /// to `within`: older tracks than that are gone. `None`: it did not.
    pub fn washed_hours_ago(&self, pos: [f32; 3], within: f32) -> Option<f32> {
        const STEP_H: f32 = 0.5;
        let looks = (within / STEP_H).ceil().max(0.0) as usize;
        (0..=looks).map(|i| i as f32 * STEP_H).find(|&h| self.rules.ai.weather.washes(self.weather_then(pos, h)))
    }

    /// The weather round `who`, as it was a moment ago.
    pub fn weather_round(&self, who: PlayerId) -> Weather {
        self.skies.round.get(&who).map_or_else(Weather::default, |r| r.2)
    }

    /// Looks at the sky over every player who walked on or waited since it was last looked at.
    pub(super) fn look_at_the_sky(&mut self) {
        let now = self.clock_s;
        let old: Vec<_> = (self.players.iter())
            .filter(|(who, p)| {
                self.skies.round.get(who).is_none_or(|(at, then, _)| flat::dist(*at, p.feet) > ANEW_M || (at[1] - p.feet[1]).abs() > 4.0 || (now - then).abs() > ANEW_S)
            })
            .map(|(who, p)| (*who, p.feet))
            .collect();
        for (who, feet) in old {
            let w = self.weather_at(feet);
            self.skies.round.insert(who, (feet, now, w));
        }
    }

    /// What `active` in the data may ask of the sky at `pos`.
    pub fn sky_at(&self, pos: [f32; 3]) -> Sky {
        let (w, s) = (self.weather_at(pos), &self.rules.ai.weather);
        Sky { fog: s.foggy(w), rain: s.rains(w), storm: s.storms(w), snow: s.snows(w) }
    }

    /// Whether it is camp `c`'s time: its hours, its window and its weather, and
    /// that it is at home where several hold a place in turn (host_holders.rs).
    pub fn camp_out(&self, c: usize) -> bool {
        let camp = &self.camps[c];
        let sky = if asks_the_sky(&camp.active) {
            self.sky_at([camp.at[0], camp.y.unwrap_or(0.0), camp.at[1]])
        } else {
            Sky::default()
        };
        camp.out_under(self.hour, self.time_s(), sky) && self.holds(&camp.id)
    }

    /// The camps in reach that wait, taken out for a look round ([`Host::go_on_waiting`]). Whoever is out of
    /// every player's reach waits for nothing: a player who comes back meets them where they are.
    pub(super) fn waiting_camps(&mut self, in_reach: &BTreeSet<usize>) -> Waiting {
        let mut waiting = std::mem::take(&mut self.skies.waiting);
        waiting.0.retain(|c| in_reach.contains(c));
        waiting
    }

    pub(super) fn go_on_waiting(&mut self, waiting: Waiting) {
        self.skies.waiting = waiting;
    }

    /// Whether whoever stands at `at` can go without being seen to go.
    pub(super) fn may_vanish(&self, at: [f32; 3], near: f32) -> bool {
        near > super::sleep::OFF_HOURS_M
            || near > LEAVES_M
                && self.population_players().all(|(_, p)| {
                    let round = engine::angle::turn_deg(p.yaw_deg, flat::yaw_to(p.feet, at));
                    flat::dist(p.feet, at) > super::sleep::OFF_HOURS_M || round.abs() > BEHIND_DEG
                })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encounters::Camp;
    use crate::host::OpenGround;
    use solvane_rules::test_rules as rules;

    /// One goblin camp at the middle that is out in the fog only, and a player `off` metres east of it.
    fn field(off: f32) -> (Host, PlayerId) {
        let camp: Camp = serde_json::from_value(serde_json::json!({
            "id": "c", "name": "C", "at": [0, 0], "active": ["fog"],
            "mobs": [{"creature": "goblin_scavenger", "level": 10, "at": [0, 0], "yaw_deg": 0}]
        }))
        .unwrap();
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        h.spawn_camps(vec![camp], |_, _, y| Ok(y.unwrap_or(0.0))).unwrap();
        h.set_hour(12.0);
        // Looking east, away from the camp.
        let who = h.join("Ada", [off, 0.0, 0.0], 90.0);
        h.let_camps_sleep([0]);
        h.set_clock(0.0);
        h.tick();
        (h, who)
    }

    fn weather(h: &mut Host, w: Option<WeatherOverride>) {
        h.force_weather(w);
        h.set_clock(h.clock_s());
        h.tick();
    }

    #[test]
    fn who_comes_with_the_fog_gets_up_far_off_and_goes_behind_ones_back() {
        let (mut h, who) = field(100.0);
        assert!(h.camp_asleep(0), "nobody is out on a fair day");
        weather(&mut h, Some(WeatherOverride::Fog));
        assert!(!h.camp_asleep(0));
        // It lifts while the player looks that way: they stay. Then the player turns round.
        h.put_player(who, [100.0, 0.0, 0.0], -90.0);
        weather(&mut h, None);
        assert!(!h.camp_asleep(0), "nobody vanishes before somebody's eyes");
        h.put_player(who, [100.0, 0.0, 0.0], 90.0);
        h.tick();
        assert!(h.camp_asleep(0));
        // The next fog finds the player on the spot: they wait until there is room.
        h.put_player(who, [30.0, 0.0, 0.0], 90.0);
        h.tick();
        weather(&mut h, Some(WeatherOverride::Fog));
        assert!(h.camp_asleep(0), "nobody appears in front of somebody");
        h.put_player(who, [80.0, 0.0, 0.0], 90.0);
        h.tick();
        assert!(!h.camp_asleep(0));
    }

    #[test]
    fn fog_shortens_the_sight_of_both_sides_and_not_under_ground() {
        let (mut h, who) = field(100.0);
        weather(&mut h, Some(WeatherOverride::Fog));
        h.keep_awake(0);
        let unit = *h.awake_mobs().iter().next().unwrap();
        let theirs = |h: &Host| h.notice_radius(&h.mobs[&unit], &h.quarry(who).unwrap());
        let mine = |h: &mut Host, m: f32| {
            h.put_player(who, [m, 0.0, 0.0], 90.0);
            h.notices(who, &h.group_eyes(who).unwrap(), unit, 1.8).0.is_some()
        };
        let (foggy, share) = (theirs(&h), h.rules.ai.weather.fog_sight);
        // (No tick from here on: nobody starts a fight.)
        let sky = |h: &mut Host, w| {
            h.force_weather(w);
            h.set_clock(h.clock_s());
        };
        sky(&mut h, None);
        assert!((foggy - share * theirs(&h)).abs() < 0.01, "{foggy}");
        let far = 0.8 * (1..200).map(|m| m as f32).take_while(|m| mine(&mut h, *m)).last().unwrap();
        assert!(mine(&mut h, far));
        sky(&mut h, Some(WeatherOverride::Fog));
        assert!(!mine(&mut h, far), "{far}");
        h.mobs.get_mut(&unit).unwrap().underground = true;
        sky(&mut h, None);
        let below = theirs(&h);
        sky(&mut h, Some(WeatherOverride::Fog));
        assert_eq!(theirs(&h), below);
    }

    #[test]
    fn a_guest_has_the_weather_that_the_host_forces() {
        let (mut h, _) = field(100.0);
        let mut net = crate::host::Publisher::new();
        h.force_weather(Some(WeatherOverride::Storm));
        let me = h.join("Bo", [101.0, 0.0, 0.0], 0.0);
        let snap = net.snapshot(&h, 0.0);
        let mut guest = Host::from_snapshot(h.rules, OpenGround, "Downs", vec![], None, &snap, me).unwrap();
        assert_eq!(guest.weather_at([0.0; 3]), h.weather_at([0.0; 3]));
        assert!(guest.sky_at([0.0; 3]).storm && guest.washed_hours_ago([0.0; 3], 4.0) == Some(0.0));
        h.force_weather(None);
        for _ in 0..=super::super::TICK_HZ as usize {
            h.tick();
        }
        let events = h.take_events();
        guest.apply_tick(&net.tick(&h, &events, 1.0), me).unwrap();
        assert_eq!(guest.forced_weather(), None);
        assert_eq!(guest.weather_at([0.0; 3]), Weather::default());
    }
}
