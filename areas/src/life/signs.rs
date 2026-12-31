//! What shows from outside who holds a place that changes hands: webs, bones,
//! bedrolls, a fire with its smoke (`data/areas/signs/<id>.json`, one file per
//! kind of holder). It comes and goes with the holder; what `stays` still lies
//! there when the place is empty.

use crate::noise::hash3;
use crate::world::P2;
use crate::AreaError;
use serde::Deserialize;
use solvane_base::flat::{dist, yaw_to};
use std::collections::BTreeMap;
use std::path::Path;

/// The things one kind of holder brings.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Sign {
    pub note: String,
    pub things: Vec<Thing>,
    /// It burns while any of them lives.
    #[serde(default)]
    pub fire: Option<Fire>,
}

/// Some copies of one prop, laid on a ring round the middle.
#[derive(Clone, Debug, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Thing {
    /// A prop of the camps and the small places.
    pub prop: String,
    pub count: [u32; 2],
    /// Nearest and farthest from the middle (m).
    pub ring: [f32; 2],
    #[serde(default = "one")]
    pub scale: [f32; 2],
    #[serde(default)]
    pub sink_m: f32,
    /// Its front looks to the middle, not anywhere.
    #[serde(default)]
    pub faces_in: bool,
    /// Stands upright on a slope, where others lie with the ground.
    #[serde(default)]
    pub upright: bool,
    /// They leave it behind.
    #[serde(default)]
    pub stays: bool,
}

fn one() -> [f32; 2] {
    [1.0; 2]
}

/// The colour a fire or a light burns in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Burns {
    Warm,
    /// The pale blue of the dead.
    Cold,
    Venom,
    Rift,
}

#[derive(Clone, Debug, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Fire {
    pub burns: Burns,
    /// The prop it burns on (the first of them), else in the middle.
    #[serde(default)]
    pub on: Option<String>,
    /// How high over the ground.
    #[serde(default)]
    pub up_m: f32,
    /// How large its flames are; 0: only a light.
    #[serde(default)]
    pub flames: f32,
    /// How large its smoke is; from 2 up a pillar one sees from afar.
    #[serde(default)]
    pub smoke: f32,
    pub light: f32,
    pub range_m: f32,
}

/// One thing where it lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lies {
    /// Which of the sign's things.
    pub thing: usize,
    pub at: P2,
    pub yaw_deg: f32,
    pub scale: f32,
}

/// All signs under `data`, by id.
pub fn load(data: &Path) -> Result<BTreeMap<String, Sign>, AreaError> {
    let files = super::listed(&data.join("areas").join("signs"))?;
    let mut signs = BTreeMap::new();
    for p in files {
        let id = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let sign: Sign = super::read(&p)?;
        let why = sign.faults(&id);
        if !why.is_empty() {
            return Err(AreaError(why.join("; ")));
        }
        signs.insert(id, sign);
    }
    Ok(signs)
}

/// Two things of a sign lie at least this far apart (m).
const APART_M: f32 = 1.3;

impl Sign {
    /// Where everything lies round `middle`, clear of `stands` (where its
    /// people stand): the same for everybody, and for whoever comes back. A
    /// thing without room is left out.
    pub fn laid(&self, seed: u64, middle: P2, stands: &[P2]) -> Vec<Lies> {
        let seed = hash3(seed, (middle[0] * 8.0) as i64, (middle[1] * 8.0) as i64);
        let mut out: Vec<Lies> = Vec::new();
        for (n, t) in self.things.iter().enumerate() {
            let roll = |i: u32, what: i64| (hash3(seed, (n as i64) << 16 | i as i64, what) % 65536) as f32 / 65536.0;
            let between = |[a, b]: [f32; 2], share: f32| a + (b - a) * share;
            let count = t.count[0] + (roll(0, 1) * (t.count[1] - t.count[0] + 1) as f32) as u32;
            for i in 0..count {
                let spot = (0..12).map(|go| {
                    let turn = std::f32::consts::TAU * roll(i, 10 + go);
                    let far = between(t.ring, roll(i, 40 + go));
                    [middle[0] + turn.sin() * far, middle[1] + turn.cos() * far]
                });
                let free = |p: &P2| out.iter().map(|o| o.at).chain(stands.iter().copied()).all(|o| dist(o, *p) >= APART_M);
                let Some(at) = spot.into_iter().find(free) else {
                    continue;
                };
                let yaw_deg = if t.faces_in { yaw_to(at, middle) } else { 360.0 * roll(i, 2) };
                out.push(Lies { thing: n, at, yaw_deg, scale: between(t.scale, roll(i, 3)) });
            }
        }
        out
    }

    /// What is wrong with file `id`.
    fn faults(&self, id: &str) -> Vec<String> {
        let mut why = Vec::new();
        for t in &self.things {
            if t.count[0] > t.count[1] || t.count[1] == 0 || t.count[1] > 12 {
                why.push(format!("sign {id}: {} needs a count from few to many, 12 at most", t.prop));
            }
            if !(0.0 <= t.ring[0] && t.ring[0] <= t.ring[1] && t.ring[1] <= 14.0) {
                why.push(format!("sign {id}: the ring of {} goes from near to far, 14 m at most", t.prop));
            }
            if !(0.2 <= t.scale[0] && t.scale[0] <= t.scale[1] && t.scale[1] <= 3.0) {
                why.push(format!("sign {id}: the scale of {} goes from small to large, 0.2 to 3", t.prop));
            }
        }
        if let Some(on) = self.fire.as_ref().and_then(|f| f.on.as_ref()) {
            if !self.things.iter().any(|t| &t.prop == on) {
                why.push(format!("sign {id}: its fire burns on {on}, which it does not have"));
            }
        }
        if self.things.is_empty() && self.fire.is_none() {
            why.push(format!("sign {id}: shows nothing"));
        }
        why
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn things_lie_in_their_ring_apart_and_the_same_for_everybody() {
        let sign: Sign = serde_json::from_str(
            r#"{"note": "", "things": [
                {"prop": "bedroll", "count": [3, 5], "ring": [2, 4], "faces_in": true},
                {"prop": "bone_pile", "count": [2, 4], "ring": [4, 7], "stays": true}]}"#,
        )
        .unwrap();
        assert!(sign.faults("x").is_empty());
        for n in 0..50 {
            let middle = [n as f32 * 91.0, -40.0];
            let stands = [[middle[0] + 2.0, middle[1] + 2.0]];
            let laid = sign.laid(7, middle, &stands);
            assert_eq!(laid, sign.laid(7, middle, &stands));
            assert!(laid.len() >= 4, "{laid:?}");
            for (i, l) in laid.iter().enumerate() {
                let (far, ring) = (dist(l.at, middle), sign.things[l.thing].ring);
                assert!(dist(l.at, stands[0]) >= APART_M);
                assert!(far > ring[0] - 0.01 && far < ring[1] + 0.01);
                assert!(laid[..i].iter().all(|o| dist(o.at, l.at) >= APART_M));
            }
        }
    }
}
