//! General knowledge, independent of the character's chart. Build the coarse
//! survey during play preparation. Only the map art worker paints it, and only
//! when the viewer's level changes. No live mob scans or precise camp markers.

use crate::bodies::Con;
use crate::encounters::Camp;
use engine::egui::{self, Color32};
use solvane_areas::{continent::Continent, life::LevelField};
use solvane_rules::{data::Rank, Rules};
use std::collections::HashMap;

const SPACING: f32 = 40.;
// Patrols threaten a corridor. Fixed encounters have a much smaller
// footprint, especially where a hard landmark borders a starter ring.
const PATROL_REACH: f32 = 200.;
const CAMP_REACH: f32 = 140.;

// The palette is for ink over warm vellum. Keep the labels and both maps
// on the same ramp. The thresholds come from the combat comparison table.
pub(super) const KEY: [(&str, [u8; 3], &str); 7] = [
    (
        "Little reward",
        [111, 118, 120],
        "Most foes here offer little experience.",
    ),
    (
        "Comfortable",
        [43, 168, 76],
        "A gentler hunt. Watch for larger packs.",
    ),
    ("Favourable", [30, 139, 232], "Good hunting for your level."),
    (
        "Evenly matched",
        [241, 196, 78],
        "Pick your fights carefully.",
    ),
    (
        "Dangerous",
        [207, 106, 36],
        "Bring help or seek easier ground.",
    ),
    (
        "Very dangerous",
        [201, 39, 50],
        "Travelling alone is ill-advised.",
    ),
    (
        "Overwhelming",
        [138, 19, 118],
        "Most foes here can overwhelm you.",
    ),
];

fn colour(score: f32) -> Color32 {
    let i = score.floor() as usize;
    let a = KEY[i].1;
    let b = KEY[(i + 1).min(KEY.len() - 1)].1;
    let mix = |k: usize| (a[k] as f32 + score.fract() * (b[k] as f32 - a[k] as f32)).round() as u8;
    // Engine composites the UI into a linear framebuffer. Premultiply there
    // before encoding the texture, so a faint wash keeps its hue over paper.
    use egui::ecolor::{gamma_u8_from_linear_f32, linear_f32_from_gamma_u8};
    // Deepen the wine end so it reads differently from grey in the distance.
    let opacity = (86. + 28. * (score - 5.).clamp(0., 1.)).round() as u8;
    let channel =
        |k| gamma_u8_from_linear_f32(linear_f32_from_gamma_u8(mix(k)) * (opacity as f32 / 255.));
    Color32::from_rgba_premultiplied(channel(0), channel(1), channel(2), opacity)
}

fn score(rules: &Rules, delta: f32) -> f32 {
    rules.delta_lerp(delta, |row| match Con::from_row(row) {
        Con::Grey => 0.,
        Con::Green => 1.,
        Con::LightBlue => 1.8,
        Con::DarkBlue => 2.,
        Con::White => 3.,
        Con::Yellow => 4.,
        Con::Orange => 5.,
        Con::Red => 6.,
    })
}

#[derive(Default, Clone, Copy)]
struct Cell {
    level: f32, // zero for water
    region: usize,
}

pub struct Peril {
    bounds: [f32; 4],
    size: [usize; 2],
    cells: Vec<Cell>,
    rules: &'static Rules,
}

impl Peril {
    /// Use the same planned population in solo and co-op, including sleeping
    /// camps. Never use a party's temporary kills to declare an area safe.
    pub fn survey(
        land: &Continent,
        field: &LevelField,
        camps: &[Camp],
        rules: &'static Rules,
    ) -> Self {
        let bounds = land.map.bounds;
        let count = |axis: usize| {
            ((bounds[axis + 2] - bounds[axis]) / SPACING)
                .ceil()
                .clamp(1., 512.) as usize
        };
        let size = [count(0), count(1)];
        let mut map = Self {
            bounds,
            size,
            cells: vec![Cell::default(); size[0] * size[1]],
            rules,
        };
        for z in 0..size[1] {
            for x in 0..size[0] {
                let p = map.centre(x, z);
                if land.coast_distance(p[0], p[1]) > 0. && land.lake_distance(p[0], p[1]) > 0. {
                    map.cells[z * size[0] + x] = Cell {
                        level: field.at(land, p),
                        region: land.region_index(p[0], p[1]),
                    };
                }
            }
        }
        map.add_encounters(camps);
        map.soften();
        map
    }

    /// Feather small pockets into the surrounding country. Never mix water
    /// into a coastal cell or change the region under the pointer.
    fn soften(&mut self) {
        let [w, h] = self.size;
        let original = self.cells.clone();
        for (i, cell) in self.cells.iter_mut().enumerate() {
            if cell.level == 0. {
                continue;
            }
            let (x, z) = (i % w, i / w);
            let mut sum = 0.;
            let mut total = 0.;
            for row in z.saturating_sub(1)..=(z + 1).min(h - 1) {
                for col in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    let level = original[row * w + col].level;
                    if level > 0. {
                        let weight = (2 - x.abs_diff(col)) * (2 - z.abs_diff(row));
                        sum += level * weight as f32;
                        total += weight as f32;
                    }
                }
            }
            cell.level = sum / total;
        }
    }

    fn add_encounters(&mut self, camps: &[Camp]) {
        let rules = self.rules;
        let ranks: HashMap<_, _> = rules
            .bestiary
            .creatures
            .iter()
            .map(|m| (m.id.as_str(), m.rank))
            .chain(
                rules
                    .bestiary
                    .bosses
                    .iter()
                    .map(|m| (m.id.as_str(), m.rank)),
            )
            .collect();
        let base = self.cells.clone();
        for camp in camps {
            // A start town's roamer (`window`) is out only now and then and
            // walks the whole ring: like a rare, it is news, not the lay of
            // the land. Painting its circuit turned the starter ring red.
            if camp.y.is_some()
                || camp.watch.is_some()
                || camp.window.is_some()
                || camp.mobs.is_empty()
            {
                continue;
            }
            // A broad warning around the tougher encounters. Estimate the
            // strongest regular opponent, with a modest allowance for packs.
            let mut count = 0usize;
            let mut strongest = 0f32;
            for (i, m) in camp.mobs.iter().enumerate() {
                if camp.named.iter().any(|pair| pair[0] == i) {
                    continue;
                }
                count += 1;
                // About as many levels as the rank's health times damage
                // (mobs.json ranks) is worth on the level_delta table.
                let bonus = match ranks.get(m.creature.as_str()) {
                    Some(Rank::Minion) => -2.,
                    Some(Rank::Veteran) => 3.,
                    Some(Rank::Boss) => 4.,
                    Some(Rank::Sovereign) => 5.,
                    _ => 0.,
                };
                strongest = strongest.max(m.level as f32 + bonus);
            }
            if count == 0 {
                continue;
            }
            let pack = if camp.starter {
                0.
            } else {
                0.5 * (count as f32).log2().min(3.)
            };
            let danger = strongest + pack;
            self.warn(&base, camp.at, danger, camp.patrol.is_some());
            if let Some(patrol) = &camp.patrol {
                // Fill long legs too. A patrol can be between waypoints.
                let mut from = camp.at;
                for &[x, z] in &patrol.route {
                    let to = [camp.at[0] + x, camp.at[1] + z];
                    let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
                    let steps = (dx.hypot(dz) / (PATROL_REACH * 0.5)).ceil() as usize;
                    for k in 1..=steps {
                        let t = k as f32 / steps as f32;
                        self.warn(&base, [from[0] + dx * t, from[1] + dz * t], danger, true);
                    }
                    from = to;
                }
            }
        }
    }

    fn step(&self, axis: usize) -> f32 {
        (self.bounds[axis + 2] - self.bounds[axis]) / self.size[axis] as f32
    }

    fn centre(&self, x: usize, z: usize) -> [f32; 2] {
        [
            self.bounds[0] + (x as f32 + 0.5) * self.step(0),
            self.bounds[1] + (z as f32 + 0.5) * self.step(1),
        ]
    }

    // Only visit nearby cells. Take the strongest local influence against
    // the original field so overlapping camps never accumulate or depend on order.
    fn warn(&mut self, base: &[Cell], at: [f32; 2], danger: f32, patrol: bool) {
        let reach = if patrol { PATROL_REACH } else { CAMP_REACH };
        let span = |k: usize| {
            let v = at[k] - self.bounds[k];
            let start = ((v - reach) / self.step(k)).floor() as usize;
            let end = ((v + reach) / self.step(k)).ceil() as usize;
            start..end.min(self.size[k])
        };
        let xs = span(0);
        let zs = span(1);
        for z in zs {
            for x in xs.clone() {
                let i = z * self.size[0] + x;
                let level = base[i].level;
                if level == 0. || self.cells[i].level >= danger {
                    continue;
                }
                let [px, pz] = self.centre(x, z);
                let d2 = (px - at[0]).powi(2) + (pz - at[1]).powi(2);
                let weight = (1. - d2 / (reach * reach)).max(0.).powi(2);
                // Keep the peak, but let the surrounding field take over quickly.
                let weight = if patrol { weight } else { weight * weight };
                self.cells[i].level = self.cells[i].level.max(level + (danger - level) * weight);
            }
        }
    }

    pub(super) fn paint(&self, viewer: u32) -> egui::ColorImage {
        let pixels = self
            .cells
            .iter()
            .map(|c| {
                if c.level == 0. {
                    Color32::TRANSPARENT
                } else {
                    colour(score(self.rules, c.level - viewer as f32))
                }
            })
            .collect();
        egui::ColorImage::new(self.size, pixels)
    }

    /// Match the texture's bilinear sampling at the cursor and the player's feet.
    pub(super) fn read(&self, at: [f32; 2], viewer: u32) -> Option<(usize, f32)> {
        let mut xy = [0.; 2];
        for k in 0..2 {
            if !(self.bounds[k]..=self.bounds[k + 2]).contains(&at[k]) {
                return None;
            }
            xy[k] = ((at[k] - self.bounds[k]) / self.step(k) - 0.5)
                .clamp(0., (self.size[k] - 1) as f32);
        }
        let get = |x: usize, z: usize| {
            self.cells[z.min(self.size[1] - 1) * self.size[0] + x.min(self.size[0] - 1)]
        };
        let nearest = get(xy[0].round() as usize, xy[1].round() as usize);
        if nearest.level == 0. {
            return None;
        }
        let [x, z] = xy.map(|v| v as usize);
        let mut sum = 0.;
        let mut weight = 0.;
        for dz in 0..=1 {
            for dx in 0..=1 {
                let c = get(x + dx, z + dz);
                if c.level == 0. {
                    continue;
                }
                let w =
                    (1. - (xy[0] - (x + dx) as f32).abs()) * (1. - (xy[1] - (z + dz) as f32).abs());
                sum += score(self.rules, c.level - viewer as f32) * w;
                weight += w;
            }
        }
        Some((
            nearest.region,
            (sum / weight).clamp(0., (KEY.len() - 1) as f32),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encounters::TownWatch;

    fn plain() -> Peril {
        static RULES: std::sync::OnceLock<Rules> = std::sync::OnceLock::new();
        Peril {
            bounds: [-220., -220., 220., 220.],
            size: [11, 11],
            cells: vec![
                Cell {
                    level: 6.,
                    region: 2
                };
                121
            ],
            rules: RULES.get_or_init(|| {
                Rules::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data"))
                    .unwrap()
            }),
        }
    }

    #[test]
    fn readings_follow_the_hero_and_interpolate_across_land_only() {
        let mut map = plain();
        map.cells[0] = Cell::default();
        map.cells[61].level = 7.;
        for (hero, expected) in [(1, 6.), (6, 3.), (13, 0.)] {
            let paint = map.paint(hero);
            assert_eq!(map.read([0.; 2], hero), Some((2, expected)));
            assert_eq!(paint.pixels[60], colour(expected));
            assert_eq!(paint.pixels[0], Color32::TRANSPARENT);
        }
        assert_eq!(map.read([20., 0.], 6), Some((2, 3.5)));
        assert_eq!(map.read([-200., -200.], 6), None);
        assert_eq!(map.read([-170., -200.], 6), Some((2, 3.)));
        assert_eq!(map.read([220., 220.], 6), Some((2, 3.)));
        assert_eq!(map.read([221., 220.], 6), None);
        map.soften();
        assert_eq!(map.cells[0].level, 0.);
        assert_eq!(map.cells[1].level, 6.);
        assert_eq!(map.cells[61].level, 6.25);
    }

    #[test]
    fn warnings_fade_without_stacking_or_revealing_hidden_foes() {
        let camp: Camp = serde_json::from_str(r#"{"id":"test","name":"test","at":[0,0],"mobs":[{"creature":"redjaw_scout","level":10}]}"#).unwrap();
        let mut watch = camp.clone();
        watch.watch = Some(TownWatch {
            centre: [0.; 2],
            radius: 30.,
        });
        let mut underground = camp.clone();
        underground.y = Some(-40.);
        let mut rare = camp.clone();
        rare.mobs.push(camp.mobs[0].clone());
        rare.mobs[1].level = 6;
        rare.named = vec![[0, 1]];
        let mut roamer = camp.clone();
        roamer.window = Some([1800., 600., 0.]);
        let mut map = plain();
        map.add_encounters(&[watch, underground, rare, roamer]);
        assert!(map.cells.iter().all(|c| c.level == 6.));

        let mut patrol = camp.clone();
        patrol.at = [-300., 0.];
        patrol.patrol = Some(crate::encounters::Patrol {
            route: vec![[0., 0.], [600., 0.]],
            pause_s: [1., 2.],
            floors: None,
        });
        let mut road = plain();
        road.add_encounters(&[patrol]);
        assert_eq!(road.cells[60].level, 10.);

        let mut pack = camp.clone();
        pack.mobs.push(camp.mobs[0].clone());
        map.add_encounters(&[pack.clone(), camp.clone(), pack.clone()]);
        let mut other = plain();
        other.add_encounters(&[camp, pack]);
        assert_eq!(map.paint(8).pixels, other.paint(8).pixels);
        assert_eq!(map.cells[60].level, 10.5);
        assert!((6.0..10.5).contains(&map.cells[63].level));
        assert_eq!(map.cells[65].level, 6.);
        map.soften();
        // Keep the landmark dangerous without washing out nearby easy ground.
        assert!(map.read([0., 0.], 8).unwrap().1 >= 4.);
        assert!(map.read([120., 0.], 8).unwrap().1 < 2.2);
    }

    /// Where a start town's low-level mobs live reads as easy for a level 8
    /// (Arnd, 2026-12-15: a red ring round Oakhaven, mostly level 1 mobs).
    #[test]
    #[ignore = "slow: plans the whole continent's camps"]
    fn starter_rings_read_easy_for_a_level_eight() {
        use solvane_areas::{dungeon::Warren, pockets::PocketPlan, world::WorldMap, Area};
        use std::sync::Arc;
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let rules = plain().rules;
        let mut looks =
            crate::encounters::CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        crate::humanoids::HumanoidSpec::load(&data)
            .unwrap()
            .register(&mut looks);
        let map = WorldMap::load(&data, "veridia").unwrap();
        let area = Arc::new(Area::load(&data.join("areas"), &map.maps[0].id).unwrap());
        let warrens = Warren::load_all(&data.join("dungeons")).unwrap();
        let base = crate::land::continent(&data, "veridia", Some(area.clone()), 8.0)
            .unwrap()
            .with_dungeons(warrens.into_iter().map(Arc::new).collect());
        let pockets = Arc::new(PocketPlan::load(&data, "veridia", &base).unwrap());
        let continent = Arc::new(base.with_pockets(pockets));
        let land = crate::ambient::CritterLand {
            area,
            continent: continent.clone(),
        };
        let life = crate::life_camps::camps(&data, &land, rules, &looks).unwrap();
        let peril = Peril::survey(&continent, &life.field, &life.camps, rules);
        let mut towns: Vec<&str> = life
            .camps
            .iter()
            .filter_map(|c| c.id.split_once("_start_").map(|(town, _)| town))
            .collect();
        towns.dedup();
        assert!(towns.len() >= 4, "start towns {towns:?}");
        for town in towns {
            let prefix = format!("{town}_start_");
            let mut read: Vec<f32> = life
                .camps
                .iter()
                .filter(|c| c.id.starts_with(&prefix))
                .filter_map(|c| peril.read(c.at, 8))
                .map(|(_, score)| score)
                .collect();
            read.sort_by(f32::total_cmp);
            let mean = read.iter().sum::<f32>() / read.len() as f32;
            let p90 = read[read.len() * 9 / 10];
            // Below "Favourable" (2): grey to light blue, with room for the
            // real camps beyond the ring.
            assert!(
                mean < 1.6 && p90 < 2.2,
                "{town}: mean {mean:.2}, p90 {p90:.2}"
            );
        }
    }
}
