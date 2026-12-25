//! Monuments: the built landmarks of the map (a lighthouse, a toll bridge's
//! arches, a sheared spire, a snapped pillar, a quarantine wall). Each is a
//! list of cut-stone pieces in its own frame round a map place, read from
//! `data/world/<continent>/monuments.json`; the game builds them in Engine
//! masonry. Their lore, ground and clutter are a `composed` pocket of the
//! same id (`pockets.json`).
//!
//! Every piece stands on the land by construction: its foot is set at the
//! lowest ground under its footprint, less `sink_m`, so nothing floats
//! ([`MonumentPlan::plan`]).

use crate::continent::Continent;
use crate::world::P2;
use crate::AreaError;
use serde::Deserialize;
use solvane_base::flat;
use solvane_base::flat::Frame;
use std::path::Path;

/// The whole file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonumentsFile {
    #[serde(default)]
    pub note: Option<String>,
    pub monuments: Vec<MonumentSpec>,
}

/// One monument: the map place it builds and its pieces.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonumentSpec {
    /// The map place (`map.json` `places[].id`).
    pub place: String,
    /// Where its middle is; none: the map place's spot.
    #[serde(default)]
    pub at: Option<P2>,
    /// Turn of its frame (Engine yaw: 0 faces +Z, 90 faces +X).
    #[serde(default)]
    pub yaw_deg: f32,
    pub seed: u32,
    pub pieces: Vec<PieceSpec>,
    /// Fires burning at it (braziers, beacons, pyres).
    #[serde(default)]
    pub fires: Vec<FireSpec>,
}

/// A fire: local spot, height over the ground there (m), size (m).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FireSpec {
    pub at: P2,
    #[serde(default)]
    pub y: f32,
    pub size: f32,
}

/// A light a piece carries: colour, intensity, reach (m), height over its
/// foot (m).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LampSpec {
    pub color: [u8; 3],
    pub intensity: f32,
    pub range_m: f32,
    pub y: f32,
}

/// One cut-stone piece in the monument's frame.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PieceSpec {
    pub shape: Shape,
    /// Local `(right, forward)` spot of its foot (m).
    #[serde(default)]
    pub at: P2,
    /// Lift of its foot over where the ground puts it (m): a gallery on a
    /// tower, a lantern on top.
    #[serde(default)]
    pub y: f32,
    /// Turn relative to the monument.
    #[serde(default)]
    pub yaw_deg: f32,
    /// Lean: pitch and roll (degrees), for a fallen drum or a toppled block.
    #[serde(default)]
    pub tilt_deg: [f32; 2],
    /// How far its foot sinks under the lowest ground beneath it (m).
    #[serde(default = "default_sink")]
    pub sink_m: f32,
    /// `ground`: the foot follows the land (default). `free`: `y` is a
    /// height over the monument's own middle ground, for pieces that sit
    /// on other pieces.
    #[serde(default)]
    pub on: On,
    /// Texture look (`data/looks` stone set), e.g. `concord_block`. Every
    /// masonry piece needs one; a prop brings its own baked materials.
    #[serde(default)]
    pub look: String,
    /// The look from afar, if it differs.
    #[serde(default)]
    pub far_look: Option<String>,
    #[serde(default)]
    pub tint: Option<[u8; 3]>,
    /// Masonry overrides: how the blocks are cut and how ruined.
    #[serde(default)]
    pub masonry: MasonrySpec,
    /// Moss, lichen, stains (0..1).
    #[serde(default)]
    pub growth: Option<[f32; 3]>,
    /// The piece glows at night like a lit window (emission, 0..10; the
    /// glow comes on as the day goes): a lighthouse's lantern glass.
    #[serde(default)]
    pub night_glow: Option<f32>,
    /// Players and mobs cannot pass it (default true).
    #[serde(default = "yes")]
    pub solid: bool,
    /// A light it carries (a lighthouse's lantern).
    #[serde(default)]
    pub lamp: Option<LampSpec>,
}

fn default_sink() -> f32 {
    0.3
}
fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum On {
    #[default]
    Ground,
    Free,
}

/// The piece's shape (Engine masonry).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Shape {
    /// A round tower or column, tapering from `radius[0]` to `radius[1]`;
    /// `shear` cuts its top on a slanted plane.
    Tower {
        radius: [f32; 2],
        height: f32,
        #[serde(default)]
        shear: Option<ShearSpec>,
    },
    /// A block of masonry `size` (x across, y up, z along).
    Block { size: [f32; 3] },
    /// A semicircular arch: opening `size[0]` wide, frame `size[1]` high,
    /// `size[2]` deep.
    Arch { size: [f32; 3] },
    /// A wall with a pointed doorway (`span` wide, jambs to `spring`, point
    /// `rise` above), `size` the wall.
    Gate {
        size: [f32; 3],
        span: f32,
        spring: f32,
        rise: f32,
    },
    /// A straight flight rising toward local +z.
    Stair {
        width: f32,
        rise: f32,
        run: f32,
        steps: u32,
    },
    /// A built model (an AssetGenerator `.glb` under the game's
    /// `assets/props`): a portcullis, a brazier, a toll barrier. `size` is its
    /// box at scale 1 (x across, y up, z along), for the ground under it and
    /// its solid.
    Prop {
        file: String,
        size: [f32; 3],
        #[serde(default = "unit")]
        scale: f32,
    },
    /// Masonry over a dungeon's raised rock.
    Shell(ShellSpec),
}

fn unit() -> f32 {
    1.0
}

/// The skin of a tower too wide to be cut from blocks, laid on rock that a
/// dungeon raises there (its `raises`: the numbers are the same). Heights are
/// the map's own.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShellSpec {
    pub radius: f32,
    /// The height of its top over its middle.
    pub crest: f32,
    /// How much the top climbs per metre along x and z.
    #[serde(default)]
    pub lean: [f32; 2],
    #[serde(default)]
    pub batter: f32,
    /// Where the wall starts, under the lowest ground.
    pub foot: f32,
    /// Set when it lies on its side along its own z: half its length.
    #[serde(default)]
    pub half_length: Option<f32>,
    /// The way in through a lying shell's torn end: across, up, radius.
    #[serde(default)]
    pub mouth: Option<[f32; 3]>,
    /// How brightly its glass and windows glow.
    pub glow: f32,
}

/// A tower's top cut: `low` to `high` m, the high side toward `toward_deg`
/// (relative to the piece), `ragged` m of broken top (0: cut clean).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShearSpec {
    pub low: f32,
    pub high: f32,
    #[serde(default)]
    pub toward_deg: f32,
    #[serde(default)]
    pub ragged: f32,
    /// A clean cut fused to glass (a spell's cut): its colour and glow.
    #[serde(default)]
    pub glaze: Option<GlazeSpec>,
}

/// A glassy skin over a clean shear cut.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlazeSpec {
    pub color: [u8; 3],
    /// Glow (emission, 0..10), always on.
    #[serde(default)]
    pub emission: f32,
}

/// Masonry settings that differ from Engine's defaults.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasonrySpec {
    #[serde(default)]
    pub course: Option<[f32; 2]>,
    #[serde(default)]
    pub block: Option<[f32; 2]>,
    #[serde(default)]
    pub chipped: Option<f32>,
    #[serde(default)]
    pub missing: Option<f32>,
    #[serde(default)]
    pub ruin: Option<f32>,
}

impl Shape {
    /// Half extents of its footprint (x, z) in its own frame, for the
    /// ground under it.
    pub fn half_footprint(&self) -> P2 {
        match self {
            Shape::Tower { radius, .. } => {
                let r = radius[0].max(radius[1]);
                [r, r]
            }
            Shape::Block { size } | Shape::Arch { size } | Shape::Gate { size, .. } => {
                [size[0] * 0.5, size[2] * 0.5]
            }
            Shape::Stair { width, run, .. } => [width * 0.5, run * 0.5],
            Shape::Prop { size, scale, .. } => [size[0] * scale * 0.5, size[2] * scale * 0.5],
            Shape::Shell(s) => [s.radius, s.half_length.unwrap_or(s.radius)],
        }
    }

    /// Local offset of the footprint's middle from the piece's foot (a
    /// stair starts at its foot and runs forward).
    fn footprint_middle(&self) -> P2 {
        match self {
            Shape::Stair { run, .. } => [0.0, run * 0.5],
            _ => [0.0, 0.0],
        }
    }
}

/// A piece placed in the world.
#[derive(Debug, Clone)]
pub struct PlacedPiece {
    pub spec: PieceSpec,
    /// Its foot (world metres).
    pub foot: [f32; 3],
    /// World yaw (degrees).
    pub yaw_deg: f32,
    /// A seed of its own.
    pub seed: u32,
}

/// A monument placed in the world.
#[derive(Debug, Clone)]
pub struct PlacedMonument {
    pub place: String,
    pub at: P2,
    pub pieces: Vec<PlacedPiece>,
    /// Fires: where (world metres) and how big.
    pub fires: Vec<([f32; 3], f32)>,
}

/// Every monument of a continent, placed on its land.
#[derive(Debug, Clone, Default)]
pub struct MonumentPlan {
    pub monuments: Vec<PlacedMonument>,
}

impl MonumentPlan {
    /// Read `data/world/<continent>/monuments.json` and place it on `c`
    /// (empty when the continent has none).
    pub fn load(data: &Path, continent_id: &str, c: &Continent) -> Result<Self, AreaError> {
        let path = data
            .join("world")
            .join(continent_id.to_lowercase())
            .join("monuments.json");
        if !path.exists() {
            return Ok(Self::default());
        }
        let file: MonumentsFile = crate::read(&path)?;
        Self::plan(
            file,
            &|id| c.map.places.iter().find(|p| p.id == id).map(|p| p.at),
            &|x, z| c.height(x, z),
        )
    }

    /// Place every monument: its middle at its map place (`place_at`), each
    /// piece's foot at the lowest ground (`height`) under its footprint.
    pub fn plan(
        file: MonumentsFile,
        place_at: &dyn Fn(&str) -> Option<P2>,
        height: &dyn Fn(f32, f32) -> f32,
    ) -> Result<Self, AreaError> {
        let mut monuments = vec![];
        for m in file.monuments {
            let at = match (m.at, place_at(&m.place)) {
                (Some(at), _) | (None, Some(at)) => at,
                (None, None) => {
                    return Err(AreaError(format!(
                        "monument {}: no map place of that id",
                        m.place
                    )))
                }
            };
            let middle = height(at[0], at[1]);
            let frame = Frame::new(at, m.yaw_deg);
            let to_world = |l: P2| frame.to_world(l);
            let mut pieces = vec![];
            for (i, p) in m.pieces.into_iter().enumerate() {
                check_piece(&m.place, i, &p)?;
                let world_xz = to_world(p.at);
                let yaw = m.yaw_deg + p.yaw_deg;
                let foot_y = match p.on {
                    On::Free => middle + p.y,
                    On::Ground => {
                        let [hx, hz] = p.shape.half_footprint();
                        let mid = p.shape.footprint_middle();
                        let [ps, pc] = flat::toward(yaw);
                        let mut low = f32::MAX;
                        for u in -2..=2 {
                            for v in -2..=2 {
                                let lx = mid[0] + hx * u as f32 * 0.5;
                                let lz = mid[1] + hz * v as f32 * 0.5;
                                let x = world_xz[0] + lx * pc + lz * ps;
                                let z = world_xz[1] - lx * ps + lz * pc;
                                low = low.min(height(x, z));
                            }
                        }
                        low - p.sink_m + p.y
                    }
                };
                pieces.push(PlacedPiece {
                    foot: [world_xz[0], foot_y, world_xz[1]],
                    yaw_deg: yaw,
                    seed: m.seed.wrapping_mul(31).wrapping_add(i as u32 * 7919),
                    spec: p,
                });
            }
            let fires = m
                .fires
                .iter()
                .map(|f| {
                    let [x, z] = to_world(f.at);
                    ([x, height(x, z) + f.y, z], f.size)
                })
                .collect();
            monuments.push(PlacedMonument {
                place: m.place,
                at,
                pieces,
                fires,
            });
        }
        Ok(Self { monuments })
    }
}

fn check_piece(place: &str, i: usize, p: &PieceSpec) -> Result<(), AreaError> {
    let bad = |why: &str| Err(AreaError(format!("monument {place}: piece {i}: {why}")));
    let finite = |v: &[f32]| v.iter().all(|x| x.is_finite());
    match &p.shape {
        Shape::Tower {
            radius,
            height,
            shear,
        } => {
            if !(finite(radius) && radius.iter().all(|r| (0.3..=24.0).contains(r)))
                || !(0.5..=160.0).contains(height)
            {
                return bad("tower radius 0.3 to 24 m, height 0.5 to 160 m");
            }
            if let Some(s) = shear {
                if !(s.low >= 0.3 && s.high >= s.low && s.low <= *height && s.ragged >= 0.0) {
                    return bad("shear inside the tower");
                }
                if s.glaze
                    .as_ref()
                    .is_some_and(|g| s.ragged != 0.0 || !(0.0..=10.0).contains(&g.emission))
                {
                    return bad("a glaze only on a clean cut (ragged 0), emission 0 to 10");
                }
            }
        }
        Shape::Block { size } | Shape::Arch { size } | Shape::Gate { size, .. } => {
            if !(finite(size) && size.iter().all(|v| *v > 0.05 && *v <= 64.0)) {
                return bad("size 0.05 to 64 m");
            }
            // The masonry kit's own limits, so a bad gate fails here, not at load.
            match &p.shape {
                Shape::Arch { size } if size[1] <= size[0] * 0.5 + 0.05 => {
                    return bad("arch higher than half its width");
                }
                Shape::Gate {
                    size,
                    span,
                    spring,
                    rise,
                } if !(*span >= 0.4
                    && *rise > span * 0.5
                    && *spring >= 0.1
                    && (size[0] - span) * 0.5 >= 0.2
                    && size[1] - spring - rise >= 0.2) =>
                {
                    return bad("gate: rise above half the span, 0.2 m of wall beside and above");
                }
                _ => {}
            }
        }
        Shape::Stair {
            width,
            rise,
            run,
            steps,
        } => {
            if !(*width >= 0.8 && *steps > 0 && *rise > 0.0 && *run > 0.0) {
                return bad("stair width 0.8 m and more, rise, run and steps");
            }
        }
        Shape::Shell(s) => {
            let numbers = [
                s.radius,
                s.crest,
                s.lean[0],
                s.lean[1],
                s.batter,
                s.foot,
                s.glow,
                s.half_length.unwrap_or(1.),
            ];
            if !finite(&numbers)
                || !(8.0..=80.0).contains(&s.radius)
                || s.crest <= s.foot
                || s.half_length.is_some_and(|b| b < 4.)
                || s.mouth
                    .is_some_and(|m| !finite(&m) || s.half_length.is_none())
            {
                return bad("a shell of 8 to 80 m radius with its crest over its foot (a mouth only when it lies)");
            }
        }
        Shape::Prop { file, size, scale } => {
            if !(file.ends_with(".glb")
                && !file.starts_with('/')
                && !file.split('/').any(|part| part == ".." || part.is_empty()))
            {
                return bad("prop file: a .glb path under assets/props");
            }
            if !(finite(size) && size.iter().all(|v| *v > 0.01 && *v <= 64.0))
                || !(0.1..=20.0).contains(scale)
            {
                return bad("prop size 0.01 to 64 m, scale 0.1 to 20");
            }
        }
    }
    let masonry = !matches!(p.shape, Shape::Prop { .. });
    if masonry == p.look.is_empty() {
        return bad("a masonry piece needs a look, a prop has none");
    }
    if p.night_glow
        .is_some_and(|g| !(0.0..=10.0).contains(&g) || !masonry)
    {
        return bad("night_glow 0 to 10, on masonry");
    }
    if !(finite(&[p.y, p.sink_m, p.yaw_deg, p.tilt_deg[0], p.tilt_deg[1]]) && p.sink_m >= 0.0) {
        return bad("y, sink_m, yaw and tilt finite, sink_m not below 0");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(json: &str) -> MonumentsFile {
        serde_json::from_str(json).expect("parses")
    }

    #[test]
    fn a_piece_stands_on_the_lowest_ground_under_it_and_turns_with_its_monument() {
        let f = file(
            r#"{"monuments":[{"place":"p","yaw_deg":90,"seed":1,"pieces":[
              {"shape":{"kind":"block","size":[4,2,2]},"at":[0,10],"look":"ashlar","sink_m":0.5},
              {"shape":{"kind":"tower","radius":[2,1],"height":8},"at":[0,0],"y":3,"on":"free","look":"ashlar"}
            ]}]}"#,
        );
        // Ground falls 1 m per metre east (+x).
        let plan = MonumentPlan::plan(f, &|_| Some([100.0, 50.0]), &|x, _| -x).unwrap();
        let p = &plan.monuments[0].pieces;
        // Forward (+z) turned 90 degrees is +x: 10 m east of the middle.
        assert!((p[0].foot[0] - 110.0).abs() < 1e-3 && (p[0].foot[2] - 50.0).abs() < 1e-3);
        // The block (4 m across, turned to run north-south, 2 m deep along
        // x) reaches 1 m east: lowest ground -111, less the sink.
        assert!((p[0].foot[1] - (-111.5)).abs() < 1e-3, "{:?}", p[0].foot);
        assert!((p[0].yaw_deg - 90.0).abs() < 1e-3);
        // A free piece hangs off the middle's ground.
        assert!((p[1].foot[1] - (-100.0 + 3.0)).abs() < 1e-3);
    }

    #[test]
    fn veridias_monuments_stand_at_map_places() {
        let data = solvane_base::repo::data();
        let map = crate::world::WorldMap::load(&data, "veridia").expect("map");
        let f: MonumentsFile =
            crate::read(&data.join("world/veridia/monuments.json")).expect("monuments.json");
        let n = f.monuments.len();
        let plan = MonumentPlan::plan(
            f,
            &|id| map.places.iter().find(|p| p.id == id).map(|p| p.at),
            &|_, _| 0.0,
        )
        .expect("every monument names a map place and its pieces are sound");
        assert_eq!(plan.monuments.len(), n);
    }

    /// The Sheared Spire's masonry is laid on the rock its dungeon raises.
    #[test]
    fn a_shell_fits_the_rock_a_dungeon_raises() {
        let data = solvane_base::repo::data();
        let f: MonumentsFile = crate::read(&data.join("world/veridia/monuments.json")).unwrap();
        let warren: serde_json::Value =
            crate::read(&data.join("dungeons/the_sheared_spire.json")).unwrap();
        let spire = f
            .monuments
            .iter()
            .find(|m| m.place == "sheared_spire")
            .unwrap();
        let raises = warren["raises"].as_array().unwrap();
        assert_eq!(spire.pieces.len(), raises.len());
        let near =
            |a: f32, b: &serde_json::Value| (a - b.as_f64().unwrap_or(0.) as f32).abs() < 0.02;
        for (p, r) in spire.pieces.iter().zip(raises) {
            let Shape::Shell(s) = &p.shape else {
                panic!("a shell")
            };
            let at = spire.at.unwrap();
            assert!(near(at[0] + p.at[0], &r["at"][0]) && near(at[1] + p.at[1], &r["at"][2]));
            assert!(near(s.crest, &r["at"][1]) && near(s.radius, &r["half_m"][0]));
            assert!(near(s.batter, &r["batter"]) && near(p.yaw_deg, &r["yaw_deg"]));
            assert!(near(s.lean[0], &r["lean"][0]) && near(s.lean[1], &r["lean"][1]));
            assert!(near(s.half_length.unwrap_or(s.radius), &r["half_m"][1]));
        }
    }

    #[test]
    fn unknown_places_and_bad_pieces_are_refused() {
        let f = file(r#"{"monuments":[{"place":"nowhere","seed":1,"pieces":[]}]}"#);
        assert!(MonumentPlan::plan(f, &|_| None, &|_, _| 0.0).is_err());
        let f = file(
            r#"{"monuments":[{"place":"p","seed":1,"pieces":[
              {"shape":{"kind":"tower","radius":[0.1,1],"height":8},"look":"ashlar"}]}]}"#,
        );
        assert!(MonumentPlan::plan(f, &|_| Some([0.0, 0.0]), &|_, _| 0.0).is_err());
    }
}
