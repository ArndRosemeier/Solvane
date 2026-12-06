//! Solvane's land from data (`data/areas/`).
//!
//! An [`Area`] is one authored map with its biome and POI recipes, planned
//! once at load: where the POIs stand, the terrain stamps they make (mounds,
//! levelled ground), and every piece of the POIs, hand spots and landmarks.
//! After that it answers pure questions for any point of the land: height,
//! slope, ground cover, whether a scattered thing may stand there.
//!
//! The renderer is someone else's job: `calibration/patch` draws an `Area`
//! in Engine. Placements use Engine's convention: metres, Y up, yaw in
//! degrees where 0 faces +Z and 90 faces +X.

pub mod data;
pub mod noise;

use data::*;
use noise::{fbm2, hash3, smoothstep, unit, Rng};
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

#[derive(Debug)]
pub struct AreaError(pub String);

impl fmt::Display for AreaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AreaError {}

fn bad<T>(msg: impl Into<String>) -> Result<T, AreaError> {
    Err(AreaError(msg.into()))
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, AreaError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| AreaError(format!("{}: {e}", path.display())))?;
    serde_json::from_str(&text).map_err(|e| AreaError(format!("{}: {e}", path.display())))
}

/// A placed piece: which part, where its foot is, how it is turned and sized.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub part: String,
    /// The foot of the piece (centre of its base), in world metres.
    pub pos: [f32; 3],
    pub yaw_deg: f32,
    /// Lean forward (about the piece's own x axis).
    pub pitch_deg: f32,
    /// Lean sideways (about the piece's own z axis); 90 lies it on its side.
    pub roll_deg: f32,
    /// Scale of the part's size along x, y, z.
    pub scale: [f32; 3],
}

/// A planned POI.
#[derive(Debug, Clone)]
pub struct Poi {
    pub recipe: String,
    pub at: [f32; 2],
    pub yaw_deg: f32,
    pub seed: u64,
    /// Nothing scattered within this distance.
    pub clear_m: f32,
    pub pieces: Vec<Piece>,
}

#[derive(Debug, Clone)]
enum StampKind {
    Mound { radius: f32, height: f32 },
    Flatten { radius: f32, level: f32 },
}

#[derive(Debug, Clone)]
struct StampAt {
    at: [f32; 2],
    kind: StampKind,
}

/// Ground cover at a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cover {
    /// 1 grass, 0 bare dry ground (the biome's dry colour).
    pub green: f32,
    pub in_field: bool,
}

/// One authored map, planned.
pub struct Area {
    pub parts: PartsFile,
    pub biome: Biome,
    pub map: MapFile,
    pub recipes: BTreeMap<String, Recipe>,
    pub pois: Vec<Poi>,
    /// Pieces of the hand spots, by hand spot id.
    pub hand_pieces: BTreeMap<String, Vec<Piece>>,
    /// Pieces of the landmarks, by landmark id.
    pub landmark_pieces: BTreeMap<String, Vec<Piece>>,
    stamps: Vec<StampAt>,
    /// Hand spot lines (from, to, clear) that keep scatter and POIs away.
    hand_lines: Vec<([f32; 2], [f32; 2], f32)>,
    /// Points that count as "something in sight": POIs, hand spot pieces, landmarks.
    sights: Vec<[f32; 2]>,
}

fn dist2(a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dz) = (a[0] - b[0], a[1] - b[1]);
    dx * dx + dz * dz
}

/// Distance from p to the segment ab, and the parameter along it.
fn seg_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> (f32, f32) {
    let (abx, abz) = (b[0] - a[0], b[1] - a[1]);
    let len2 = abx * abx + abz * abz;
    let t = if len2 > 0.0 {
        (((p[0] - a[0]) * abx + (p[1] - a[1]) * abz) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let q = [a[0] + abx * t, a[1] + abz * t];
    (dist2(p, q).sqrt(), t)
}

/// Local (x, z) turned by Engine yaw and moved to `at`.
fn to_world(at: [f32; 2], yaw_deg: f32, l: [f32; 2]) -> [f32; 2] {
    let (s, c) = yaw_deg.to_radians().sin_cos();
    [at[0] + l[0] * c + l[1] * s, at[1] - l[0] * s + l[1] * c]
}

/// Engine yaw whose local +X runs along (dx, dz).
fn yaw_along(dx: f32, dz: f32) -> f32 {
    (-dz).atan2(dx).to_degrees()
}

impl Area {
    /// Load `maps/<map>.json` from a `data/areas` folder with its biome,
    /// recipes and parts, and plan it.
    pub fn load(dir: &Path, map: &str) -> Result<Area, AreaError> {
        let parts: PartsFile = read(&dir.join("parts.json"))?;
        let map: MapFile = read(&dir.join("maps").join(format!("{map}.json")))?;
        let biome: Biome = read(&dir.join("biomes").join(format!("{}.json", map.biome)))?;
        let mut recipes = BTreeMap::new();
        for id in &map.pois.recipes {
            let r: Recipe = read(&dir.join("pois").join(format!("{id}.json")))?;
            if &r.id != id {
                return bad(format!("pois/{id}.json has id {}", r.id));
            }
            recipes.insert(id.clone(), r);
        }
        Area::plan(parts, biome, map, recipes)
    }

    /// Check names and plan the map: landmarks, hand spots, then POIs until
    /// one is in sight from (almost) everywhere.
    pub fn plan(
        parts: PartsFile,
        biome: Biome,
        map: MapFile,
        recipes: BTreeMap<String, Recipe>,
    ) -> Result<Area, AreaError> {
        let known = |name: &str, what: &str| -> Result<(), AreaError> {
            if parts.parts.contains_key(name) {
                Ok(())
            } else {
                bad(format!("{what} uses part '{name}', which parts.json does not have"))
            }
        };
        for s in &biome.scatter {
            known(&s.part, &format!("scatter rule {}", s.id))?;
        }
        for r in recipes.values() {
            for p in &r.parts {
                known(&p.part, &format!("recipe {}", r.id))?;
            }
        }
        for h in &map.hand_spots {
            for p in &h.parts {
                known(&p.part, &format!("hand spot {}", h.id))?;
            }
        }
        for l in &map.landmarks {
            for p in &l.parts {
                known(&p.part, &format!("landmark {}", l.id))?;
            }
        }
        for (id, share) in &map.pois.open_share {
            if !recipes.contains_key(id) || *share < 0.0 {
                return bad(format!("open_share names '{id}', not a recipe of the map"));
            }
        }
        let mut area = Area {
            parts,
            biome,
            map,
            recipes,
            pois: vec![],
            hand_pieces: BTreeMap::new(),
            landmark_pieces: BTreeMap::new(),
            stamps: vec![],
            hand_lines: vec![],
            sights: vec![],
        };
        area.plan_hand_spots()?;
        area.plan_landmarks()?;
        area.plan_pois()?;
        Ok(area)
    }

    pub fn seed(&self) -> u64 {
        self.map.seed
    }

    pub fn in_bounds(&self, x: f32, z: f32) -> bool {
        let b = self.map.bounds;
        x >= b[0] && z >= b[1] && x <= b[2] && z <= b[3]
    }

    // ---------------------------------------------------------------- land

    /// The biome's land before roads, landmarks and stamps.
    fn natural(&self, x: f32, z: f32) -> f32 {
        let t = &self.biome.terrain;
        let s = self.map.seed;
        t.base_m
            + t.swell.amp_m * fbm2(s ^ 0x51, x / t.swell.scale_m, z / t.swell.scale_m, t.swell.octaves)
            + t.roll.amp_m * fbm2(s ^ 0xA3, x / t.roll.scale_m, z / t.roll.scale_m, t.roll.octaves)
            + t.hills.as_ref().map_or(0.0, |o| o.amp_m * fbm2(s ^ 0x6B, x / o.scale_m, z / o.scale_m, o.octaves))
    }

    /// Landmark hills on top of the natural land.
    fn raised(&self, x: f32, z: f32) -> f32 {
        let mut h = self.natural(x, z);
        for l in &self.map.landmarks {
            let d = dist2([x, z], l.at).sqrt();
            h += l.raise_m * (1.0 - smoothstep(0.0, l.raise_radius_m, d));
        }
        for spot in &self.map.hand_spots {
            let Some(aq) = &spot.aqueduct else { continue };
            let Some(v) = &aq.valley else { continue };
            let (d, t) = seg_dist([x, z], aq.from, aq.to);
            if d < v.half_width_m {
                // Deepest under the middle of the aqueduct, rounded across.
                let along = (std::f32::consts::PI * t).sin().max(0.0).powf(0.7);
                let across = 1.0 - smoothstep(0.0, v.half_width_m, d);
                h -= v.depth_m * along * across;
            }
        }
        h
    }

    /// Distance to the nearest road's centre line, with the road's width and
    /// the point on it.
    pub fn road(&self, x: f32, z: f32) -> Option<(f32, f32, [f32; 2])> {
        let mut best: Option<(f32, f32, [f32; 2])> = None;
        for r in &self.map.roads {
            for w in r.points.windows(2) {
                let (d, t) = seg_dist([x, z], w[0], w[1]);
                if best.is_none_or(|b| d < b.0) {
                    let q = [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t];
                    best = Some((d, r.width_m, q));
                }
            }
        }
        best
    }

    /// Land with roads levelled across, before POI stamps.
    fn base(&self, x: f32, z: f32) -> f32 {
        let h = self.raised(x, z);
        match self.road(x, z) {
            Some((d, width, q)) => {
                let flat = width * 0.5 + 1.0;
                let w = 1.0 - smoothstep(flat, flat + self.biome.terrain.road_flatten_m, d);
                if w <= 0.0 {
                    h
                } else {
                    // The road follows the land lengthways and is level across.
                    let along = self.raised(q[0], q[1]);
                    h + (along - h) * w
                }
            }
            None => h,
        }
    }

    /// Ground height at a point (what the terrain draws and walkers stand on).
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let mut h = self.base(x, z);
        for s in &self.stamps {
            let d2 = dist2([x, z], s.at);
            match s.kind {
                StampKind::Mound { radius, height } => {
                    if d2 < radius * radius {
                        let t = 1.0 - d2 / (radius * radius);
                        h += height * t * t.sqrt();
                    }
                }
                StampKind::Flatten { radius, level } => {
                    let outer = radius * 1.6;
                    if d2 < outer * outer {
                        let w = 1.0 - smoothstep(radius, outer, d2.sqrt());
                        h += (level - h) * w;
                    }
                }
            }
        }
        h
    }

    /// Rise per metre at a point.
    pub fn slope(&self, x: f32, z: f32) -> f32 {
        let dx = self.height(x + 1.0, z) - self.height(x - 1.0, z);
        let dz = self.height(x, z + 1.0) - self.height(x, z - 1.0);
        (dx * dx + dz * dz).sqrt() * 0.5
    }

    fn base_slope(&self, x: f32, z: f32) -> f32 {
        let dx = self.base(x + 1.0, z) - self.base(x - 1.0, z);
        let dz = self.base(x, z + 1.0) - self.base(x, z - 1.0);
        (dx * dx + dz * dz).sqrt() * 0.5
    }

    /// Is the point in a barley field (a cell of the turned field grid that
    /// is a field, on gentle land, off the road and clear of the places)?
    pub fn in_field(&self, x: f32, z: f32) -> bool {
        let f = &self.biome.ground.fields;
        let (s, c) = f.turn_deg.to_radians().sin_cos();
        let seed = self.map.seed;
        let wx = x + f.warp_m * noise::noise2(seed ^ 0x3A, x / 90.0, z / 90.0);
        let wz = z + f.warp_m * noise::noise2(seed ^ 0x3B, x / 90.0, z / 90.0);
        let (u, v) = (wx * c - wz * s, wx * s + wz * c);
        let (cu, cv) = ((u / f.cell_m[0]).floor(), (v / f.cell_m[1]).floor());
        // Cells come in sizes: some fields are two cells long.
        let road_d = self.road(x, z).map_or(f32::MAX, |r| r.0);
        let near = 1.0 - smoothstep(f.near_road_m * 0.6, f.near_road_m, road_d);
        let share = f.share * (f.far_share + (1.0 - f.far_share) * near);
        if unit(hash3(seed ^ 0xF1E1D, cu as i64, (cv * 0.5).floor() as i64 * 2 + (unit(hash3(seed ^ 0xF1E1E, cu as i64, 0)) < 0.5) as i64 * ((cv as i64).rem_euclid(2)))) >= share {
            return false;
        }
        // A strip of grass between fields.
        let (fu, fv) = (u / f.cell_m[0] - cu, v / f.cell_m[1] - cv);
        let margin = [1.8 / f.cell_m[0], 1.8 / f.cell_m[1]];
        if fu < margin[0] || fu > 1.0 - margin[0] || fv < margin[1] || fv > 1.0 - margin[1] {
            return false;
        }
        // The whole cell must be gentle: judge it at its centre.
        let (mu, mv) = ((cu + 0.5) * f.cell_m[0], (cv + 0.5) * f.cell_m[1]);
        let (mx, mz) = (mu * c + mv * s, -mu * s + mv * c);
        if self.base_slope(mx, mz) > f.max_slope {
            return false;
        }
        if self.road(x, z).is_some_and(|(d, w, _)| d < w * 0.5 + 6.0) {
            return false;
        }
        !self.blocked_by_places(x, z, 4.0)
    }

    /// Ground cover at a point.
    pub fn cover(&self, x: f32, z: f32) -> Cover {
        let g = &self.biome.ground;
        let mut green = 1.0;
        if let Some((d, w, _)) = self.road(x, z) {
            let edge = w * 0.5;
            if d < edge + g.verge.width_m {
                green = if d < edge { 0.0 } else { g.verge.green };
            }
        }
        let in_field = green > 0.5 && self.in_field(x, z);
        if in_field {
            green = g.fields.green;
        }
        Cover { green, in_field }
    }

    // ------------------------------------------------------------- clearing

    /// Within `margin` of a POI's or hand spot's clear zone, or a landmark?
    fn blocked_by_places(&self, x: f32, z: f32, margin: f32) -> bool {
        for p in &self.pois {
            let r = p.clear_m + margin;
            if dist2([x, z], p.at) < r * r {
                return true;
            }
        }
        for (a, b, clear) in &self.hand_lines {
            if seg_dist([x, z], *a, *b).0 < clear + margin {
                return true;
            }
        }
        for l in &self.map.landmarks {
            if dist2([x, z], l.at).sqrt() < 10.0 + margin {
                return true;
            }
        }
        false
    }

    /// May a scattered thing of this rule stand here?
    pub fn allows(&self, rule: &ScatterRule, x: f32, z: f32) -> bool {
        let slope = self.slope(x, z);
        if rule.max_slope.is_some_and(|m| slope > m) || rule.min_slope.is_some_and(|m| slope < m) {
            return false;
        }
        if self.road(x, z).is_some_and(|(d, w, _)| d < w * 0.5 + 1.0 + rule.clear_m) {
            return false;
        }
        if rule.not_in_fields && self.in_field(x, z) {
            return false;
        }
        !self.blocked_by_places(x, z, rule.clear_m)
    }

    // ------------------------------------------------------------- planning

    fn part_height(&self, part: &str) -> f32 {
        self.parts.parts.get(part).map_or(1.0, |p| p.size[1])
    }

    /// Expand part rules around `at` (turned by `yaw`) into pieces.
    fn expand(
        &self,
        rules: &[PartRule],
        at: [f32; 2],
        yaw: f32,
        rng: &mut Rng,
        mound_radius: Option<f32>,
    ) -> Vec<Piece> {
        let mut out = Vec::new();
        // Local spots of each row rule, by part, for `on_row`.
        let mut rows: BTreeMap<String, Vec<([f32; 2], f32)>> = BTreeMap::new();
        let row_step = rng.f32();
        for rule in rules {
            // Local (x, z), extra lift, and whether the spot faces outwards.
            let mut spots: Vec<([f32; 2], f32, Option<f32>)> = Vec::new();
            let centre = rule.centre.unwrap_or([0.0, 0.0]);
            if let Some(row) = &rule.row {
                let n = row.count[0] + ((row_step * (row.count[1] - row.count[0] + 1) as f32) as u32).min(row.count[1] - row.count[0]);
                let step = row.step_m[0] + (row.step_m[1] - row.step_m[0]) * row_step;
                let mut list = vec![];
                for i in 0..n {
                    let lx = (i as f32 - (n as f32 - 1.0) * 0.5) * step;
                    spots.push(([centre[0] + lx, centre[1]], 0.0, None));
                    list.push(([centre[0] + lx, centre[1]], 0.0));
                }
                rows.insert(rule.part.clone(), list);
            } else if let Some(base) = &rule.on_row {
                let lift = self.part_height(base);
                for (p, _) in rows.get(base).cloned().unwrap_or_default() {
                    spots.push((p, lift, None));
                }
            } else if let Some(sp) = &rule.ring {
                let n = rng.count(sp.count);
                let start = rng.f32() * std::f32::consts::TAU;
                for i in 0..n {
                    let a = start + i as f32 / n.max(1) as f32 * std::f32::consts::TAU + (rng.f32() - 0.5) * 0.35;
                    let r = rng.range(sp.radius_m);
                    spots.push(([centre[0] + a.sin() * r, centre[1] + a.cos() * r], 0.0, Some(a.to_degrees())));
                }
            } else if let Some(sp) = &rule.scatter {
                let n = rng.count(sp.count);
                for _ in 0..n {
                    let a = rng.f32() * std::f32::consts::TAU;
                    let r = rng.range(sp.radius_m);
                    spots.push(([centre[0] + a.sin() * r, centre[1] + a.cos() * r], 0.0, Some(rng.f32() * 360.0)));
                }
            } else {
                let mut p = rule.at.unwrap_or(centre);
                if rule.mound_edge {
                    if let Some(r) = mound_radius {
                        p[1] = -(r - 1.2);
                    }
                }
                if rule.jitter_m > 0.0 {
                    p[0] += (rng.f32() - 0.5) * 2.0 * rule.jitter_m;
                    p[1] += (rng.f32() - 0.5) * 2.0 * rule.jitter_m;
                }
                spots.push((p, 0.0, None));
            }
            for (local, lift, facing) in spots {
                if let Some(c) = rule.chance {
                    if !rng.chance(c) {
                        continue;
                    }
                }
                let s = rule.scale.map_or(1.0, |r| rng.range(r));
                let hs = rule.height_scale.map_or(1.0, |r| rng.range(r));
                let mut piece_yaw = match (rule.yaw_deg, facing) {
                    (Some(y), _) => yaw + y,
                    (None, Some(f)) => yaw + f,
                    (None, None) => yaw,
                };
                piece_yaw += (rng.f32() - 0.5) * 2.0 * rule.yaw_jitter_deg;
                let tilt = rule.tilt_deg.map_or(0.0, |r| rng.range(r));
                let dir = rng.f32() * std::f32::consts::TAU;
                let (mut pitch, mut roll) = (tilt * dir.cos(), tilt * dir.sin());
                if rule.fallen {
                    pitch = 0.0;
                    roll = 82.0 + rng.f32() * 8.0;
                }
                if rule.lying {
                    roll = 90.0;
                }
                let w = to_world(at, yaw, local);
                let ground = self.height(w[0], w[1]);
                let size = self.parts.parts.get(&rule.part).map_or([1.0; 3], |p| p.size);
                let is_rock = self.parts.parts.get(&rule.part).is_some_and(|p| p.shape == PartShape::Rock);
                // Sink the foot a little so no edge floats on a slope.
                let sink = if is_rock { 0.25 * size[1] * s } else { 0.06 + 0.04 * size[1] * s * hs + 0.01 * tilt };
                out.push(Piece {
                    part: rule.part.clone(),
                    pos: [w[0], ground - sink + rule.lift_m + lift, w[1]],
                    yaw_deg: piece_yaw,
                    pitch_deg: pitch,
                    roll_deg: roll,
                    scale: [s, s * hs, s],
                });
            }
        }
        out
    }

    fn plan_hand_spots(&mut self) -> Result<(), AreaError> {
        let spots = self.map.hand_spots.clone();
        for (i, spot) in spots.iter().enumerate() {
            let mut pieces = Vec::new();
            if let Some(aq) = &spot.aqueduct {
                pieces.extend(self.aqueduct(aq)?);
                self.hand_lines.push((aq.from, aq.to, spot.clear_m));
            }
            let mut rng = Rng::new(self.map.seed ^ hash3(0xAD, i as i64, 0));
            pieces.extend(self.expand(&spot.parts, [0.0, 0.0], 0.0, &mut rng, None));
            for p in &pieces {
                if self.parts.parts.get(&p.part).is_some_and(|d| d.shape != PartShape::Tree) {
                    self.sights.push([p.pos[0], p.pos[2]]);
                }
            }
            self.hand_pieces.insert(spot.id.clone(), pieces);
        }
        Ok(())
    }

    /// An aqueduct: piers at every station, an arch and the water channel
    /// over every span that still stands.
    fn aqueduct(&self, aq: &Aqueduct) -> Result<Vec<Piece>, AreaError> {
        if aq.spans < 1 {
            return bad("an aqueduct needs at least one span");
        }
        let n = aq.spans as usize;
        let (dx, dz) = (aq.to[0] - aq.from[0], aq.to[1] - aq.from[1]);
        let len = (dx * dx + dz * dz).sqrt();
        let step = len / n as f32;
        let yaw = yaw_along(dx / len, dz / len);
        let stations: Vec<[f32; 2]> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                [aq.from[0] + dx * t, aq.from[1] + dz * t]
            })
            .collect();
        let grounds: Vec<f32> = stations.iter().map(|s| self.height(s[0], s[1])).collect();
        let deck = grounds.iter().cloned().fold(f32::MIN, f32::max) + aq.deck_clear_m;
        let pier = self.parts.parts.get("pier").map_or(2.2, |p| p.size[0]);
        let channel_h = self.parts.parts.get("channel").map_or(1.4, |p| p.size[1]);
        let clear = step - pier;
        let ring = 0.6;
        let arch_h = clear * 0.5 + ring;
        let pier_top = deck - channel_h;
        let mut out = vec![];
        for (i, (s, g)) in stations.iter().zip(&grounds).enumerate() {
            let full = pier_top - g + 0.5;
            let share = aq.short_piers.get(&i.to_string()).copied().unwrap_or(1.0);
            out.push(Piece {
                part: "pier".into(),
                pos: [s[0], g - 0.5, s[1]],
                yaw_deg: yaw,
                pitch_deg: 0.0,
                roll_deg: 0.0,
                scale: [1.0, full * share, 1.0],
            });
        }
        for j in 0..n {
            if aq.broken_spans.contains(&(j as u32)) {
                continue;
            }
            let mid = [(stations[j][0] + stations[j + 1][0]) * 0.5, (stations[j][1] + stations[j + 1][1]) * 0.5];
            out.push(Piece {
                part: "arch".into(),
                pos: [mid[0], pier_top - arch_h, mid[1]],
                yaw_deg: yaw,
                pitch_deg: 0.0,
                roll_deg: 0.0,
                scale: [clear, arch_h, 1.0],
            });
            // Where the valley makes the piers tall, a lower row of arches
            // ties them, as on the great Concord bridges.
            let low_top = pier_top - arch_h - 1.2;
            if low_top - arch_h > grounds[j].max(grounds[j + 1]) + 3.0 {
                out.push(Piece {
                    part: "arch".into(),
                    pos: [mid[0], low_top - arch_h, mid[1]],
                    yaw_deg: yaw,
                    pitch_deg: 0.0,
                    roll_deg: 0.0,
                    scale: [clear, arch_h, 1.0],
                });
            }
            out.push(Piece {
                part: "channel".into(),
                pos: [mid[0], pier_top, mid[1]],
                yaw_deg: yaw,
                pitch_deg: 0.0,
                roll_deg: 0.0,
                scale: [step, 1.0, 1.0],
            });
        }
        Ok(out)
    }

    fn plan_landmarks(&mut self) -> Result<(), AreaError> {
        let marks = self.map.landmarks.clone();
        for (i, l) in marks.iter().enumerate() {
            let mut rng = Rng::new(self.map.seed ^ hash3(0x1A, i as i64, 0));
            let pieces = self.expand(&l.parts, l.at, 0.0, &mut rng, None);
            self.sights.push(l.at);
            self.landmark_pieces.insert(l.id.clone(), pieces);
        }
        Ok(())
    }

    fn sight_samples(&self) -> Vec<[f32; 2]> {
        let b = self.map.bounds;
        let step = 12.5;
        let mut v = vec![];
        let mut z = b[1] + step * 0.5;
        while z < b[3] {
            let mut x = b[0] + step * 0.5;
            while x < b[2] {
                v.push([x, z]);
                x += step;
            }
            z += step;
        }
        v
    }

    /// Share of the map's ground from which a POI, a hand spot or a landmark
    /// is within `sight_m`.
    pub fn sight_coverage(&self) -> f32 {
        let samples = self.sight_samples();
        let r2 = self.map.pois.sight_m * self.map.pois.sight_m;
        let seen = samples
            .iter()
            .filter(|s| self.sights.iter().any(|p| dist2(**s, *p) <= r2))
            .count();
        seen as f32 / samples.len().max(1) as f32
    }

    /// Where something worth looking at stands (for the walking audit).
    pub fn sight_points(&self) -> &[[f32; 2]] {
        &self.sights
    }

    fn add_poi(&mut self, recipe: &str, at: [f32; 2], yaw: f32, seed: u64) {
        let r = self.recipes[recipe].clone();
        let mut rng = Rng::new(seed);
        let mut mound = None;
        if let Some(st) = &r.stamp {
            if let (Some(rr), Some(hr)) = (st.mound_radius_m, st.mound_height_m) {
                let radius = rng.range(rr);
                let height = rng.range(hr);
                mound = Some(radius);
                self.stamps.push(StampAt { at, kind: StampKind::Mound { radius, height } });
            }
            if let Some(fr) = st.flatten_radius_m {
                let radius = rng.range(fr);
                let level = self.base(at[0], at[1]);
                self.stamps.push(StampAt { at, kind: StampKind::Flatten { radius, level } });
            }
        }
        let pieces = self.expand(&r.parts, at, yaw, &mut rng, mound);
        self.sights.push(at);
        self.pois.push(Poi { recipe: recipe.into(), at, yaw_deg: yaw, seed, clear_m: r.clear_m, pieces });
    }

    /// Can a POI of this recipe stand here?
    fn fits(&self, r: &Recipe, at: [f32; 2]) -> bool {
        if !self.in_bounds(at[0], at[1]) {
            return false;
        }
        let w = &r.where_;
        if let Some(max) = w.max_slope {
            // Judge the whole footprint, not one point.
            let rad = r.clear_m * 0.7;
            for (ox, oz) in [(0.0, 0.0), (rad, 0.0), (-rad, 0.0), (0.0, rad), (0.0, -rad)] {
                if self.base_slope(at[0] + ox, at[1] + oz) > max {
                    return false;
                }
            }
        }
        if let Some(away) = w.away_from_road_m {
            if self.road(at[0], at[1]).is_some_and(|(d, _, _)| d < away + r.clear_m) {
                return false;
            }
        }
        if self.blocked_by_places(at[0], at[1], r.clear_m) {
            return false;
        }
        let gap = self.map.pois.min_gap_m;
        !self.pois.iter().any(|p| dist2(p.at, at) < gap * gap)
    }

    fn plan_pois(&mut self) -> Result<(), AreaError> {
        let seed = self.map.seed;
        let ids: Vec<String> = self.map.pois.recipes.clone();
        // 1. Along the roads.
        for (ri, road) in self.map.roads.clone().iter().enumerate() {
            for id in &ids {
                let r = self.recipes[id].clone();
                if r.where_.on != "road_side" {
                    continue;
                }
                let every = r.where_.every_m.ok_or_else(|| AreaError(format!("{id}: road_side needs every_m")))?;
                let offset = r.where_.offset_m.unwrap_or([4.0, 5.0]);
                let mut rng = Rng::new(seed ^ hash3(0x0AD, ri as i64, id.len() as i64));
                let mut next = rng.range([every[0] * 0.3, every[0]]);
                let mut walked = 0.0;
                for w in road.points.windows(2) {
                    let (dx, dz) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
                    let len = (dx * dx + dz * dz).sqrt();
                    while next <= walked + len {
                        let t = (next - walked) / len;
                        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
                        let off = rng.range(offset) + road.width_m * 0.5;
                        let (nx, nz) = (-dz / len * side, dx / len * side);
                        let at = [w[0][0] + dx * t + nx * off, w[0][1] + dz * t + nz * off];
                        // Face the road.
                        let yaw = (-nx).atan2(-nz).to_degrees();
                        let poi_seed = rng.next_u64();
                        if self.in_bounds(at[0], at[1])
                            && !self.blocked_by_places(at[0], at[1], r.clear_m)
                            && self.base_slope(at[0], at[1]) < 0.35
                        {
                            self.add_poi(id, at, yaw, poi_seed);
                        }
                        next += rng.range(every);
                    }
                    walked += len;
                }
            }
        }
        // 2. Off the roads: wherever nothing is in sight yet, until (almost)
        // everywhere something is.
        let open: Vec<(String, f32)> = ids
            .iter()
            .filter(|id| self.recipes[*id].where_.on == "open")
            .map(|id| (id.clone(), self.map.pois.open_share.get(id).copied().unwrap_or(1.0)))
            .collect();
        let total: f32 = open.iter().map(|o| o.1).sum();
        if open.is_empty() || total <= 0.0 {
            return Ok(());
        }
        let b = self.map.bounds;
        let cell = self.map.pois.min_gap_m;
        let mut candidates = vec![];
        let (nx, nz) = (((b[2] - b[0]) / cell) as i64, ((b[3] - b[1]) / cell) as i64);
        for iz in 0..nz {
            for ix in 0..nx {
                let h = hash3(seed ^ 0xC0DE, ix, iz);
                let jx = unit(h);
                let jz = unit(h.rotate_left(21));
                candidates.push((h, [b[0] + (ix as f32 + 0.15 + 0.7 * jx) * cell, b[1] + (iz as f32 + 0.15 + 0.7 * jz) * cell]));
            }
        }
        candidates.sort_by_key(|c| c.0);
        let samples = self.sight_samples();
        let r2 = self.map.pois.sight_m * self.map.pois.sight_m;
        let mut seen: Vec<bool> = samples.iter().map(|s| self.sights.iter().any(|p| dist2(*s, *p) <= r2)).collect();
        for (h, at) in candidates {
            // Only where it brings something into sight that was not.
            let helps = samples.iter().zip(&seen).any(|(s, v)| !v && dist2(*s, at) <= r2 * 0.6);
            if !helps {
                continue;
            }
            let mut pick = unit(h.rotate_left(7)) * total;
            let mut order = open.clone();
            // Try the drawn recipe first, then the others.
            order.rotate_left(open.iter().position(|(_, w)| { pick -= w; pick < 0.0 }).unwrap_or(0));
            for (id, _) in order {
                let r = self.recipes[&id].clone();
                if self.fits(&r, at) {
                    let yaw = unit(h.rotate_left(33)) * 360.0;
                    self.add_poi(&id, at, yaw, h);
                    for (s, v) in samples.iter().zip(seen.iter_mut()) {
                        *v |= dist2(*s, at) <= r2;
                    }
                    break;
                }
            }
        }
        Ok(())
    }

    /// Every piece of the map: landmarks, hand spots, POIs.
    pub fn all_pieces(&self) -> impl Iterator<Item = &Piece> {
        self.landmark_pieces
            .values()
            .flatten()
            .chain(self.hand_pieces.values().flatten())
            .chain(self.pois.iter().flat_map(|p| p.pieces.iter()))
    }

    /// The biome's dry ground colour as sRGB bytes.
    pub fn dry_ground_rgb(&self) -> [u8; 3] {
        hex(&self.biome.ground.dry_ground).unwrap_or([196, 170, 120])
    }
}

/// `#RRGGBB` to bytes.
pub fn hex(s: &str) -> Option<[u8; 3]> {
    let s = s.strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}
