//! Cinderwick's upper storeys. All addresses are east, up and south from the rotunda.
use super::{Venue, VenueKind, WorldMap};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};

/// Read-only after load. Mutate only via PalaceSurvey::load.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PalaceSurvey {
    anchor: [f32; 3],
    pub decks: BTreeMap<String, [f32; 5]>,
    pub ways: Vec<Vec<String>>,
    pub wells: Vec<(String, Option<String>, String)>,
    pub rooms: BTreeMap<String, String>,
    pub residents: Vec<(String, String, f32, f32, f32)>,
    pub encounters: Vec<(String, f32, f32, String, u32)>,
    pub clues: Vec<(String, String, f32, f32, String, String)>,
    /// What can be read in Ada's room: id, side of the room, metres to the
    /// right and ahead of its middle, how high, title, text.
    pub ada: Vec<(String, String, f32, f32, f32, String, String)>,
}

impl PalaceSurvey {
    const SOURCE: &'static str = include_str!("../../../data/world/veridia/thirteenth_hour.json");

    /// Keep a town cached only as long as it carries this exact survey.
    pub fn with_survey(&self, print: engine_shelf::Print) -> engine_shelf::Print {
        print.and(Self::SOURCE.as_bytes())
    }

    fn load() -> Self {
        let v: Self = serde_json::from_str(Self::SOURCE).expect("palace survey");
        v.check().expect("connected palace floors");
        v
    }

    fn check(&self) -> Result<(), String> {
        let mut edges = Vec::new();
        let mut seen = BTreeSet::from(["rotunda"]);
        for way in &self.ways {
            for pair in way.windows(2) {
                let [a, b] = [pair[0].as_str(), pair[1].as_str()];
                let [x, y, z, u, v] = self.decks[a];
                let [i, j, k, w, h] = self.decks[b];
                let run = if x == i {
                    (z - k).abs() - v - h
                } else if k == z {
                    (x - i).abs() - u - w
                } else {
                    0.
                };
                if run <= 0. || (j - y).abs() > run * 0.55 {
                    return Err(format!("invalid flight {a} to {b}"));
                }
                edges.push((a, b));
            }
        }
        for (_, base, lip) in &self.wells {
            let [x, y, z, u, v] = self.decks[lip];
            if u < 6. || v < 6. {
                return Err(format!("narrow lip {lip}"));
            }
            if let Some(base) = base {
                let [a, b, c, ..] = self.decks[base];
                if a != x || c != z || b >= y {
                    return Err(format!("displaced well {lip}"));
                }
                edges.push((base, lip));
            }
        }
        for _ in 0..self.decks.len() {
            let n = seen.len();
            for &(a, b) in &edges {
                if seen.contains(a) {
                    seen.insert(b);
                }
                if seen.contains(b) {
                    seen.insert(a);
                }
            }
            if n == seen.len() {
                break;
            }
        }
        if seen.len() != self.decks.len() {
            return Err("unconnected landing".into());
        }
        let fits = |key: &str, a: f32, b: f32| {
            let [_, _, _, u, v] = self.decks[key];
            if a.abs() + 1. > u || b.abs() + 1. > v {
                Err(format!("off deck {key}"))
            } else {
                Ok(())
            }
        };
        for (_, key, a, b, _) in &self.residents {
            fits(key, *a, *b)?;
        }
        for (key, a, b, _, _) in &self.encounters {
            fits(key, *a, *b)?;
        }
        for (_, key, a, b, _, _) in &self.clues {
            fits(key, *a, *b)?;
        }
        Ok(())
    }

    /// The public well aprons are part of the town for encounters, even
    /// where they stand outside its normal settlement radius.
    pub fn on_quay(&self, market: [f32; 2], x: f32, z: f32) -> bool {
        let [ox, _, oz] = self.origin(market, 0.);
        self.wells
            .iter()
            .filter(|w| w.1.is_none())
            .any(|(_, _, lip)| {
                let [u, _, v] = self.local(lip, 0., 0.);
                solvane_base::flat::dist([ox + u, oz + v], [x, z]) <= 28.
            })
    }

    pub fn origin(&self, market: [f32; 2], datum: f32) -> [f32; 3] {
        let [x, y, z] = self.anchor;
        [market[0] + x, datum + y, market[1] + z]
    }
    pub fn local(&self, key: &str, a: f32, b: f32) -> [f32; 3] {
        let [x, y, z, ..] = self.decks[key];
        [x + a, y, z + b]
    }
    pub(super) fn post_venues(&self) -> impl Iterator<Item = Venue> + '_ {
        self.residents.iter().map(|(id, key, a, b, yaw)| {
            let p = self.local(key, *a, *b);
            Venue {
                id: id.clone(),
                name: format!(
                    "Thirteenth Hour · {} · {}",
                    self.rooms.get(key).map_or("Landing", String::as_str),
                    solvane_base::words::spaced(id.trim_start_matches("th_"))
                ),
                kind: if key == "kitchen" {
                    VenueKind::Bakery
                } else {
                    VenueKind::Hall
                },
                at: std::array::from_fn(|i| self.anchor[i] + p[i]),
                yaw_deg: *yaw,
            }
        })
    }
}

impl WorldMap {
    pub fn palace(&self) -> Option<&'static PalaceSurvey> {
        static PLAN: OnceLock<PalaceSurvey> = OnceLock::new();
        (self.id.eq_ignore_ascii_case("veridia")
            && self.places.iter().any(|p| p.id == "cinderwick"))
        .then(|| PLAN.get_or_init(PalaceSurvey::load))
    }
}
#[test]
fn the_palace_has_two_public_wells_and_every_room_connects() {
    let p = PalaceSurvey::load();
    assert_eq!(p.wells.iter().filter(|w| w.1.is_none()).count(), 2);
    assert_eq!(p.post_venues().count(), 13);
    assert!(!p.on_quay([0., 0.], 0., 0.));
    for (name, _, key) in p.wells.iter().filter(|w| w.1.is_none()) {
        let [x, _, z] = p.local(key, 0., 0.);
        assert!(
            p.on_quay([0., 0.], x + p.anchor[0], z + p.anchor[2]),
            "{name}"
        );
    }
    assert!(p.encounters.iter().all(|(k, ..)| matches!(
        k.as_str(),
        "pantry" | "roses" | "dressing" | "storm" | "winter" | "index" | "drum"
    )));
}
