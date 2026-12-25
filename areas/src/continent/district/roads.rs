//! Historic roads are surveyed after the modern network has reserved its
//! clearances. Reserving them first would erase the cliffs they go through.
use super::{seg_dist, Continent, District, Ground, Passage, P2};
use crate::noise::{noise2, smoothstep};
use crate::recipes::RoadUse;
use crate::world::{dist as distance, inside, polyline_distance, Place, Road};

#[derive(Clone, Debug)]
pub struct OldRoad {
    pub from_road: String,
    pub to_place: String,
    /// Junction, start and end of the excavation, destination apron.
    pub line: [P2; 4],
    pub state: RoadUse,
}

fn lerp(a: P2, b: P2, t: f32) -> P2 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

struct Survey<'a> {
    roads: &'a [Road],
    land: &'a dyn Fn(f32, f32) -> f32,
    dry: &'a dyn Fn(P2) -> bool,
}

impl Survey<'_> {
    /// Reject water, uncut spurs, and grades that would require switchbacks.
    /// Charge for climbing even if the slopes are navigable.
    fn cost(&self, d: &District, line: [P2; 4]) -> Option<f32> {
        let mut cost = 0.;
        for (i, pair) in line.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            let length = distance(a, b);
            let steps = (length / 4.).ceil().max(1.);
            cost += length * if i == 1 { 1.5 } else { 1. };
            let mut last = (self.land)(a[0], a[1]);
            for k in 0..=steps as usize {
                let p = lerp(a, b, k as f32 / steps);
                if i != 1 && d.as_cut(p[0], p[1]).rise > 0.1 {
                    return None;
                }
                let h = (self.land)(p[0], p[1]);
                let climb = (h - last).abs();
                if climb > 0.30 * length / steps || !(self.dry)(p) {
                    return None;
                }
                last = h;
                cost += 2. * climb;
            }
        }
        Some(cost)
    }

    /// Probe parallel lines along the journey. Only bore between the
    /// toes of the obstruction, leaving the approaches on existing land.
    fn alignment(
        &self,
        d: &District,
        a: P2,
        place: &Place,
        offset: f32,
    ) -> Option<(f32, Passage, [P2; 4])> {
        let end = place.at;
        let len = distance(a, end);
        let normal = [(end[1] - a[1]) / len, (a[0] - end[0]) / len];
        let at = |s: f32| {
            let p = lerp(a, end, s / len);
            [p[0] + normal[0] * offset, p[1] + normal[1] * offset]
        };
        let apron = place.footprint_m.unwrap_or(15.).max(10.);
        let last = len - apron;
        let mut rock = (0..=(last / 8.) as usize)
            .map(|i| i as f32 * 8.)
            .filter(|&s| {
                let [x, z] = at(s);
                d.as_cut(x, z).rise > 0.1
            });
        let start = rock.next()? - 16.;
        let finish = rock.next_back()? + 16.;
        if start < 6. || finish > last - 6. || finish - start > 2.5 * d.spec.passage_m[1] {
            return None;
        }
        let (b, c) = (at(start), at(finish));
        let target = lerp(end, c, apron / distance(end, c));
        let line = [a, b, c, target];
        let passage = Passage::made(b, c);
        if !d.roofs(&passage) {
            return None;
        }
        let cost = self.cost(d, line)?;
        Some((cost, passage, line))
    }

    fn crossing(&self, d: &District, place: &Place) -> Option<(f32, Passage)> {
        let mut joins = vec![];
        for road in self.roads {
            for pair in road.line.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let (dist, t) = seg_dist(place.at, a, b);
                if dist > 2200. {
                    continue;
                }
                if dist < place.footprint_m.unwrap_or(0.) + 100. {
                    return None;
                }
                let step = 80. / distance(a, b).max(1.);
                for i in -3..=3 {
                    let p = lerp(a, b, (t + i as f32 * step).clamp(0., 1.));
                    joins.push((distance(p, place.at), road, p));
                }
            }
        }
        joins.sort_by(|a, b| a.0.total_cmp(&b.0));
        joins.dedup_by(|a, b| distance(a.2, b.2) < 1.);
        let nearest = joins.first()?.0;
        let mut best = None;
        // A road around the back of a mountain may be close as the crow
        // flies. Survey each approach independently, including junctions.
        for (length, road, a) in joins.into_iter().take(36) {
            if length > nearest * 1.6 + 120. {
                break;
            }
            let steps = (length / 8.).ceil() as usize;
            let blocked = (0..steps)
                .filter(|i| {
                    let [x, z] = lerp(a, place.at, *i as f32 / steps as f32);
                    d.as_cut(x, z).rise > d.spec.roof_m
                })
                .take(5)
                .count();
            if blocked < 5 {
                continue;
            }
            for offset in [0., 40., -40., 80., -80., 130., -130.] {
                let Some((cost, mut way, line)) = self.alignment(d, a, place, offset) else {
                    continue;
                };
                if best.as_ref().is_some_and(|(score, _)| *score <= cost) {
                    continue;
                }
                let state = match place.kind.as_str() {
                    "settlement" => RoadUse::Maintained,
                    "landmark" | "way_spire" => RoadUse::Repurposed,
                    "camp" => RoadUse::Forgotten,
                    _ => RoadUse::Abandoned,
                };
                way.road = Some(OldRoad {
                    from_road: road.id.clone(),
                    to_place: place.id.clone(),
                    line,
                    state,
                });
                best = Some((cost, way));
            }
        }
        best
    }
}

impl District {
    pub fn old_roads(&self) -> impl Iterator<Item = &OldRoad> {
        self.passages.iter().filter_map(|p| p.road.as_ref())
    }

    pub(super) fn crossings(&self, ground: &Ground) -> Vec<Passage> {
        let limit = self.spec.passages_made.min(self.spec.passages) as usize;
        let Some(c) = ground.network.filter(|_| limit > 0) else {
            return vec![];
        };
        let survey = Survey {
            roads: &c.map.roads,
            land: ground.shored,
            // Hydrology is baked after district placement. Check the source
            // waterways too, before the river and lake indices exist.
            dry: &|p| {
                c.water_level(p[0], p[1]).is_none()
                    && c.patch_at(p[0], p[1]).is_none()
                    && c.map
                        .rivers
                        .iter()
                        .all(|r| polyline_distance(&r.line, p, false) > r.width_m * 0.5 + 5.)
                    && !c.map.lakes.iter().any(|l| inside(&l.outline, p))
            },
        };
        let mut choices: Vec<_> = c
            .map
            .places
            .iter()
            .filter(|p| p.region == c.map.regions[self.region].id && p.ground != "offshore")
            .filter_map(|p| survey.crossing(self, p))
            .collect();
        choices.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut selected: Vec<Passage> = vec![];
        for (_, way) in choices {
            if selected
                .iter()
                .all(|other| way.line.iter().all(|s| other.line_off(s.at) > 35.))
            {
                selected.push(way);
                if selected.len() >= limit {
                    break;
                }
            }
        }
        selected
    }
}

impl Continent {
    /// Distance and preservation within the road and verge. Keep distant
    /// ground samples out of the noise and segment calculations.
    pub fn old_track(&self, x: f32, z: f32) -> Option<(f32, RoadUse)> {
        let mut closest = None;
        let mut best = 6.;
        for d in &self.districts {
            if !super::super::in_box(&d.road_bounds, x, z) {
                continue;
            }
            for road in d.old_roads() {
                for w in road.line.windows(2) {
                    let [a, b] = [w[0], w[1]];
                    if x < a[0].min(b[0]) - best
                        || x > a[0].max(b[0]) + best
                        || z < a[1].min(b[1]) - best
                        || z > a[1].max(b[1]) + best
                    {
                        continue;
                    }
                    let (distance, _) = seg_dist([x, z], a, b);
                    if distance < best {
                        best = distance;
                        closest = Some((distance, road.state));
                    }
                }
            }
        }
        closest
    }

    /// The same gaps in the paving admit turf. Reused alignments keep
    /// two fresh wheel tracks even through a gap.
    pub(in crate::continent) fn road_remains(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        use RoadUse::*;
        let (off, state) = self.old_track(x, z)?;
        let wear = noise2(self.map.seed ^ 0x7A81, x / 21., z / 21.);
        let flags = match state {
            Maintained => 1.,
            Abandoned => 0.24 + 0.63 * smoothstep(-0.4, 0.5, wear),
            Forgotten => 0.08 + 0.58 * smoothstep(0.02, 0.6, wear),
            Repurposed => 0.38 + 0.37 * smoothstep(-0.4, 0.5, wear),
        };
        let wheels = if matches!(state, Maintained | Repurposed) {
            1. - smoothstep(0.15, 0.52, (off - 0.85).abs())
        } else {
            0.
        };
        Some((
            (flags * (1. - smoothstep(1.45, 2.7, off))).max(wheels),
            wheels,
        ))
    }
}

/// Exercise the survey independently of any particular continent. A road
/// along one side of the test land serves a string of possible destinations
/// on the other. A flooded belt has to make the same crossing impossible.
#[cfg(test)]
pub(super) fn surveyed(d: &District) -> Vec<super::Way> {
    let road = Road {
        id: "west".into(),
        name: String::new(),
        class: "road".into(),
        width_m: 6.,
        surface: "earth".into(),
        line: vec![[-510., -470.], [-510., 470.]],
        crossings: vec![],
        wind_m: 0.,
    };
    let survey = Survey {
        roads: &[road],
        land: &|x, _| 50. + 0.01 * x,
        dry: &|_| true,
    };
    let mut found = vec![];
    for z in (-400..=400).step_by(80) {
        let place: Place = serde_json::from_value(serde_json::json!({
            "id":"camp","name":"Camp","region":"test","kind":"camp","at":[510,z],"ground":"keep"
        }))
        .unwrap();
        if let Some((_, p)) = survey.crossing(d, &place) {
            let route = p.road.as_ref().unwrap();
            assert_eq!(route.from_road, "west");
            assert_eq!(route.to_place, place.id);
            let wet = Survey {
                dry: &|p| p[0].abs() > 50.,
                ..survey
            };
            assert!(wet.cost(d, route.line).is_none());
            found.push(p.way());
            break;
        }
    }
    found
}
