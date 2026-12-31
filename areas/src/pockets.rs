//! Data-driven micro-recipes (`pockets`), causal frontier spillover vignettes,
//! and diegetic road wayfinding (signposts at road forks and Silver Concord
//! milestones along major roads).
//!
//! Engine-free: `data/world/<continent>/pockets.json` is loaded and planned
//! against a baked [`Continent`], then attached via [`Continent::with_pockets`].
//! The plan answers pure spatial queries (terrain shaping, ragged ground paint,
//! tree/cliff suppression, local atmosphere, and inspectable wayfinding clues)
//! while `game/src/pockets.rs` draws the 3D props, pools, particles, lights,
//! and sounds in Engine.

pub mod borders;

use solvane_base::flat::{self, Frame};
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::path::Path;

use serde::Deserialize;

use crate::continent::Continent;
use crate::noise::{fbm2, smoothstep};
use crate::world::P2;
use crate::AreaError;

/// Top-level JSON file (`data/world/<continent>/pockets.json`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PocketsFile {
    #[serde(default)]
    pub note: String,
    pub pockets: Vec<PocketSpec>,
    #[serde(default)]
    pub blue_holes: Vec<BlueHole>,
    #[serde(default)]
    pub wayfinding: WayfindingSpec,
}

/// A submerged drop with a level foot and an unbroken swim up the middle.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct BlueHole {
    at: [f32; 2],
    radius_m: f32,
    drop_m: f32,
}

/// Rules for deterministic road signposts and Concord stone milestones.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WayfindingSpec {
    #[serde(default = "default_milestone_spacing")]
    pub milestone_spacing_m: f32,
    #[serde(default = "default_verge_offset")]
    pub verge_offset_m: f32,
    #[serde(default = "default_settlement_clear")]
    pub settlement_clear_m: f32,
    #[serde(default = "default_river_clear")]
    pub river_clear_m: f32,
}

impl Default for WayfindingSpec {
    fn default() -> Self {
        Self {
            milestone_spacing_m: default_milestone_spacing(),
            verge_offset_m: default_verge_offset(),
            settlement_clear_m: default_settlement_clear(),
            river_clear_m: default_river_clear(),
        }
    }
}

fn default_milestone_spacing() -> f32 {
    450.0
}
fn default_verge_offset() -> f32 {
    2.2
}
fn default_settlement_clear() -> f32 {
    14.0
}
fn default_river_clear() -> f32 {
    18.0
}
fn default_one() -> f32 {
    1.0
}
fn default_paint_strength() -> f32 {
    0.88
}

/// Visual/architectural archetype for a micro-recipe pocket or vignette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum PocketKind {
    // Signature Hero Pockets
    CrownScar,
    SteamingTerraces,
    PaleRotGrove,
    UpdraftMonoliths,
    GlassOrchard,
    WildfireScar,
    /// Built from data alone: its habitat-pocket `parts` (barrows, gullies,
    /// tors, thickets...) and its `dress` (landmark props and Engine models
    /// placed by rule). The new story pockets of the pockets-and-life spec.
    Composed,
}

/// A habitat pocket that is part of a composed story pocket (`parts`):
/// planned with the open land's pockets, so it shapes the land, is dressed
/// and offers homes and perches like any other of its kind.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct StoryPart {
    /// A habitat pocket kind (`data/areas/pocket_kinds.json`).
    pub kind: String,
    /// Local `(right, forward)` offset from the pocket's middle (m).
    #[serde(default)]
    pub at: P2,
    pub radius_m: f32,
    /// Width of a long kind (gully, dry_wash).
    #[serde(default)]
    pub width_m: Option<f32>,
    /// Turn relative to the pocket's `yaw_deg`.
    #[serde(default)]
    pub yaw_deg: f32,
    #[serde(default)]
    pub den: bool,
}

/// The dressing that puts a lettered road signpost in a story pocket: the
/// wayfinding plan gives it arms down the roads beside it.
pub const SIGNPOST_DRESS: &str = "signpost";

/// One rule of a composed pocket's dressing: what to place and where.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Dress {
    /// `prop:<key>` (a pocket `.glb` prop), `lod:<family>` (an Engine rock,
    /// tree, log or plant family of the pocket assets) or `signpost` (a
    /// lettered road signpost, see [`SIGNPOST_DRESS`]).
    pub what: String,
    /// Local `(right, forward)` spot; with `ring` it is the ring's middle.
    #[serde(default)]
    pub at: P2,
    /// Place `count` copies at random distances in this range round `at`
    /// (a ring or a scatter); none: all at `at`.
    #[serde(default)]
    pub ring: Option<[f32; 2]>,
    /// Keep a ring to this arc of directions (local degrees, 0 = forward).
    #[serde(default)]
    pub arc_deg: Option<[f32; 2]>,
    #[serde(default = "one_u32")]
    pub count: u32,
    #[serde(default = "one_one")]
    pub scale: [f32; 2],
    /// Non-uniform stretch (x, y, z) times the scale.
    #[serde(default)]
    pub stretch: Option<[f32; 3]>,
    /// Turn relative to the pocket's yaw; none: random.
    #[serde(default)]
    pub yaw_deg: Option<f32>,
    /// Ring pieces face the middle (`in`) or away (`out`), plus `yaw_deg`.
    #[serde(default)]
    pub face: Option<String>,
    /// Random tilt up to this many degrees (pitch and roll).
    #[serde(default)]
    pub tilt_deg: f32,
    /// How it leans, instead of a random tilt: pitch (forward) and roll (to its left), degrees.
    #[serde(default)]
    pub lean_deg: Option<[f32; 2]>,
    /// How far it sinks into the ground, times its scale (m).
    #[serde(default)]
    pub sink_m: f32,
    #[serde(default)]
    pub tint: Option<[u8; 3]>,
    /// A box players and mobs cannot walk through: half extents (m) times scale.
    #[serde(default)]
    pub solid: Option<[f32; 3]>,
    /// A small lamp at each copy: colour, intensity, range (m), height (m).
    #[serde(default)]
    pub lamp: Option<DressLamp>,
}

#[derive(Debug, Clone, Copy, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct DressLamp {
    pub color: [u8; 3],
    pub intensity: f32,
    pub range_m: f32,
    pub height_m: f32,
}

fn one_u32() -> u32 {
    1
}
fn one_one() -> [f32; 2] {
    [1.0, 1.0]
}

/// How far out the bank round a level pad or a crater runs into the land, in
/// radii. Within the pocket's own rim it stood on a slope as a steep, smooth
/// hump of rock: ten metres of it on the low side of the Crown-Scar.
const BANK: f32 = 2.0;

/// Terrain shaping applied smoothly inside a pocket footprint.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PocketTerrain {
    None,
    /// Concave crater/hollow depression with an optional raised outer rim.
    Bowl {
        depth_m: f32,
        rim_m: f32,
    },
    /// Level circular/elliptical terrace pad around the pocket center.
    Pad {
        #[serde(default = "default_one")]
        blend: f32,
    },
    /// Stepped descending limestone/travertine basins along `yaw_deg`.
    Terrace {
        steps: u32,
        drop_m: f32,
    },
}

impl Default for PocketTerrain {
    fn default() -> Self {
        Self::None
    }
}

/// Ground paint material role blended over a pocket's ragged footprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum PocketPaint {
    Scorched,
    Travertine,
    /// Grey, wet ground over hot water: grit, mud, a pale crust in patches and moss at the edge.
    Sinter,
    MossHollow,
    Gravel,
    Alkali,
    Ash,
    Trodden,
}

/// Ground painting, foliage, and cliff rules inside a pocket.
#[derive(Debug, Clone, Copy, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct PocketGround {
    pub paint: PocketPaint,
    #[serde(default = "default_paint_strength")]
    pub paint_strength: f32,
    /// Radius (m) within which wild trees/rocks are cleared (defaults to `radius_m`).
    #[serde(default)]
    pub clear_trees_m: f32,
    /// 0..1 suppression of ground cover grass.
    #[serde(default)]
    pub suppress_grass: f32,
    /// 0..1 suppression of tall wild grass / wildflowers.
    #[serde(default)]
    pub suppress_wild: f32,
    /// Suppress voxel cliff extrusion over delicate stone rims / terraces.
    #[serde(default)]
    pub suppress_cliffs: bool,
}

/// Local atmospheric tint/haze blended smoothly into `AirFollow` near a pocket.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct PocketAir {
    pub haze: f32,
    #[serde(default)]
    pub haze_height_m: Option<f32>,
    pub distance_scale: f32,
    #[serde(default)]
    pub ground: Option<[u8; 3]>,
    /// Distance (m) over which this pocket's air blends into regional air.
    pub reach_m: f32,
}

/// Diegetic lore clue & one-time exploration XP attached to a pocket's anchor.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct PocketLore {
    /// Human-scale foreground object label (e.g. "Weathered Warning Post").
    pub anchor_label: String,
    /// Short heading shown when inspected.
    pub title: String,
    /// 2–3 grounded sentences in Solvane's frontier tone.
    pub body: String,
    /// One-time discovery XP awarded when newly charted (0 for small vignettes).
    #[serde(default)]
    pub discovery_xp: f32,
}

/// One authored micro-recipe pocket or roadside/frontier vignette.
#[derive(Debug, Clone, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct PocketSpec {
    pub id: String,
    pub name: String,
    pub kind: PocketKind,
    pub at: P2,
    pub radius_m: f32,
    /// Elongation along the `yaw_deg` forward axis (1.0 = circular; >1.0 = wind-swath ellipse).
    #[serde(default = "default_one")]
    pub aspect: f32,
    /// Orientation in Engine yaw degrees (0 faces +Z, 90 faces +X).
    #[serde(default)]
    pub yaw_deg: f32,
    pub seed: u64,
    #[serde(default)]
    pub terrain: PocketTerrain,
    pub ground: PocketGround,
    #[serde(default)]
    pub air: Option<PocketAir>,
    /// Optional positional emitter kind from `data/sounds.json` (e.g. "brook", "travel_node").
    #[serde(default)]
    pub audio: Option<String>,
    /// Whether walking here adds a pin to the vellum map and awards discovery XP.
    #[serde(default)]
    pub discoverable: bool,
    #[serde(default)]
    pub lore: Option<PocketLore>,
    /// Habitat pockets that make up a `composed` pocket.
    #[serde(default)]
    pub parts: Vec<StoryPart>,
    /// Landmark props and models of a `composed` pocket.
    #[serde(default)]
    pub dress: Vec<Dress>,
    /// What a pocket sits by on purpose: `coast` (cliff and cove pockets),
    /// `water` (river and pond banks) or `steep` (a canyon or crag); the
    /// dry-land and gentle-slope checks let it be.
    #[serde(default)]
    pub by: Option<String>,
    /// Local spot of the inspectable anchor (lore) of a `composed` pocket.
    #[serde(default)]
    pub anchor: Option<P2>,
}

/// A pocket planned onto a concrete [`Continent`].
#[derive(Debug, Clone, engine_shelf::Keep)]
pub struct PlannedPocket {
    pub spec: PocketSpec,
    /// Un-pocketed continent height at `spec.at`, used as the stable reference
    /// level for `Bowl`, `Pad`, and `Terrace` shaping.
    pub center_y: f32,
    /// The rock of the walls of its region (recipe `ground.cliff`): what its
    /// loose stones are of.
    pub rock: String,
    /// World-space bounding box `[min_x, min_z, max_x, max_z]`.
    pub bbox: [f32; 4],
}

impl PlannedPocket {
    /// Local `(right_x, forward_z)` relative to `spec.at`, turned by `-yaw_deg`.
    pub fn local(&self, x: f32, z: f32) -> (f32, f32) {
        let [lx, lz] = Frame::new(self.spec.at, self.spec.yaw_deg).to_own([x, z]);
        (lx, lz)
    }

    /// World `[x, z]` from local `(right_x, forward_z)`.
    pub fn world_xz(&self, lx: f32, lz: f32) -> P2 {
        Frame::new(self.spec.at, self.spec.yaw_deg).to_world([lx, lz])
    }

    /// Normalized elliptical distance (`0` at center, `1` at edge), with gentle
    /// FBM domain-warping on the outer skirt so natural pockets never read as
    /// stamped circles.
    pub fn norm_dist(&self, x: f32, z: f32) -> f32 {
        let r = self.spec.radius_m.max(1.0);
        let aspect = self.spec.aspect.max(1.0);
        let (lx, lz) = self.local(x, z);
        let u_raw = (lx / r).hypot(lz / (r * aspect));
        if u_raw > BANK {
            return u_raw;
        }
        // Architectural stone terraces stay cleanly circular inside their ring;
        // organic clearings get ragged FBM edges.
        let warp_amp = match self.spec.kind {
            PocketKind::UpdraftMonoliths => 0.04,
            PocketKind::CrownScar | PocketKind::SteamingTerraces => 0.08,
            _ => 0.14,
        };
        let warp_start = match self.spec.kind {
            PocketKind::UpdraftMonoliths => 0.72,
            _ => 0.35,
        };
        let n = fbm2(
            self.spec.seed ^ 0x50C1_E7,
            x / (r * 0.42).max(4.0),
            z / (r * 0.42).max(4.0),
            3,
        );
        let warp = smoothstep(warp_start, 0.9, u_raw) * (1.0 - smoothstep(1.0, 1.4, u_raw));
        (u_raw + n * warp_amp * warp).max(0.0)
    }
}

/// An elevated roost / perch point computed deterministically from a pocket's
/// rock-crown or monolith geometry (used by harpies, drakes, and griffins).
#[derive(Debug, Clone, Copy, PartialEq, engine_shelf::Keep)]
pub struct PerchPoint {
    /// World `[x, y, z]` perch surface (strictly above local ground).
    pub at: [f32; 3],
    /// Facing yaw in Engine degrees (`0` faces `+Z`, `90` faces `+X`).
    pub yaw_deg: f32,
    /// Usable ledge/capstone footprint radius (m).
    pub radius_m: f32,
}

/// One stepped geothermal basin in a `SteamingTerraces` pocket, shared between
/// terrain shaping (`areas`), Engine water filling (`land`), and travertine rim
/// rock/steam placement (`pockets`).
#[derive(Debug, Clone, Copy)]
pub struct TerraceBasin {
    /// Local `(right_x, forward_z)` offset from pocket center (m).
    pub local: [f32; 2],
    /// Elliptical pool water radii `(rx, rz)` inside the travertine rim (m).
    pub radii: [f32; 2],
    /// World water surface elevation (m).
    pub water_y: f32,
    /// Whether this basin vents a rising steam plume.
    pub steam: bool,
}

impl PlannedPocket {
    /// Canonical water surface elevation for `CrownScar`'s crater lake.
    pub fn crown_water_y(&self) -> f32 {
        self.center_y - 1.38
    }

    /// Canonical water surface elevation for `PaleRotGrove`'s damp hollow floor puddle.
    pub fn hollow_water_y(&self) -> f32 {
        self.center_y - 1.72
    }

    /// Canonical 7 wider overlapping stepped crescent basins for `SteamingTerraces`,
    /// ordered highest to lowest so each upper scalloped travertine rim cascades
    /// directly into the turquoise pool below it.
    pub fn terrace_basins(&self) -> [TerraceBasin; 7] {
        let cy = self.center_y;
        [
            TerraceBasin {
                local: [-1.8, -12.4],
                radii: [6.4, 4.3],
                water_y: cy + 2.02,
                steam: true,
            },
            TerraceBasin {
                local: [5.2, -7.8],
                radii: [6.2, 4.2],
                water_y: cy + 1.34,
                steam: true,
            },
            TerraceBasin {
                local: [-6.4, -4.6],
                radii: [6.0, 4.1],
                water_y: cy + 0.68,
                steam: true,
            },
            TerraceBasin {
                local: [0.2, -0.4],
                radii: [7.2, 4.7],
                water_y: cy + 0.04,
                steam: true,
            },
            TerraceBasin {
                local: [5.8, 4.4],
                radii: [6.2, 4.1],
                water_y: cy - 0.60,
                steam: true,
            },
            TerraceBasin {
                local: [-5.0, 6.2],
                radii: [6.0, 4.0],
                water_y: cy - 1.22,
                steam: true,
            },
            TerraceBasin {
                local: [0.6, 10.6],
                radii: [5.8, 3.8],
                water_y: cy - 1.80,
                steam: false,
            },
        ]
    }

    /// Canonical elevated roost/perch points derived from this pocket's tall
    /// monoliths (`UpdraftMonoliths` sheared column tops).
    pub fn perches(&self, height: &dyn Fn(f32, f32) -> f32) -> Vec<PerchPoint> {
        use std::f32::consts::{PI, TAU};
        match self.spec.kind {
            PocketKind::UpdraftMonoliths => {
                let col_r = 8.4f32;
                let mut out = Vec::with_capacity(8);
                for i in 0..8 {
                    let a = i as f32 * TAU / 8.0 + PI / 8.0;
                    let pt = self.world_xz(a.cos() * col_r, a.sin() * col_r);
                    let gy = height(pt[0], pt[1]);
                    let base_scale = 1.18 + (i % 3) as f32 * 0.10;
                    let top_y = gy - 0.06 + 2.966 * base_scale;
                    let yaw_deg = (a.to_degrees() + self.spec.yaw_deg + 180.0).rem_euclid(360.0);
                    out.push(PerchPoint {
                        at: [pt[0], top_y, pt[1]],
                        yaw_deg,
                        radius_m: 0.92,
                    });
                }
                out
            }
            _ => Vec::new(),
        }
    }

    /// Shape terrain height `h` at `(x, z)` smoothly; returns `h` unchanged at `u >= 1.0`.
    pub fn shape_height(&self, x: f32, z: f32, h: f32) -> f32 {
        if !in_box(&self.bbox, x, z) {
            return h;
        }
        let u = self.norm_dist(x, z);
        if let PocketTerrain::Pad { blend } = self.spec.terrain {
            let w = blend.clamp(0.0, 1.0) * (1.0 - smoothstep(0.62, BANK, u));
            return h + (self.center_y - h) * w;
        }
        let bowl = matches!(self.spec.terrain, PocketTerrain::Bowl { .. });
        if u >= if bowl { BANK } else { 1.0 } {
            return h;
        }
        match self.spec.terrain {
            PocketTerrain::None | PocketTerrain::Pad { .. } => h,
            PocketTerrain::Bowl { depth_m, rim_m } => {
                // Concave bowl down to `center_y - depth_m`, with a gentle rim
                // hump around u = 0.68, fading to natural `h` by u = `BANK`.
                let bowl = -depth_m * (1.0 - smoothstep(0.0, 0.64, u).powf(1.55));
                let rim_band = ((u - 0.68) / 0.15).powi(2);
                let rim_noise = 1.0 + 0.18 * fbm2(self.spec.seed ^ 0x71A1, x / 9.0, z / 9.0, 2);
                let rim = rim_m * (-rim_band).exp() * rim_noise * (1.0 - smoothstep(0.84, 1.0, u));
                let target = self.center_y + bowl + rim;
                let blend = 1.0 - smoothstep(0.68, BANK, u);
                h + (target - h) * blend
            }
            PocketTerrain::Terrace { steps, drop_m } => {
                let steps = steps.max(1);
                let (lx, lz) = self.local(x, z);
                let r = (self.spec.radius_m * self.spec.aspect.max(1.0)).max(1.0);
                // 0 at uphill back (-r), 1 at downhill front (+r).
                let t = ((lz / r + 1.0) * 0.5).clamp(0.0, 1.0);
                let sf = t * steps as f32;
                let idx = sf.floor().min((steps - 1) as f32);
                let frac = sf - idx;
                let step_t = (idx + smoothstep(0.76, 1.0, frac)) / steps as f32;
                let mut target = self.center_y + drop_m * (0.5 - step_t);
                // Sculpt watertight concave scalloped travertine basins from lowest to
                // highest so each upper basin's rim cascades directly over the lower pool.
                if self.spec.kind == PocketKind::SteamingTerraces {
                    for (bi, b) in self.terrace_basins().into_iter().enumerate().rev() {
                        let rx = (lx - b.local[0]) / b.radii[0];
                        let rz = (lz - b.local[1]) / b.radii[1];
                        let ang = rz.atan2(rx);
                        let scallop = 1.0 + 0.06 * (ang * 3.0 + bi as f32 * 1.1).sin();
                        let e = rx.hypot(rz) / scallop;
                        if e < 1.30 {
                            let floor_y = b.water_y - 0.85;
                            let rim_y = b.water_y + 0.26;
                            let basin_y = if e < 0.88 {
                                let k = smoothstep(0.48, 0.88, e);
                                floor_y + (b.water_y - 0.14 - floor_y) * k
                            } else if e < 1.08 {
                                let k = smoothstep(0.88, 1.03, e);
                                (b.water_y - 0.14) + (rim_y - (b.water_y - 0.14)) * k
                            } else {
                                rim_y
                            };
                            let bw = 1.0 - smoothstep(1.05, 1.30, e);
                            target = target + (basin_y - target) * bw;
                        }
                    }
                }
                let w = 1.0 - smoothstep(0.68, 1.0, u);
                h + (target - h) * w
            }
        }
    }

    /// World position of the pocket's foreground human-scale anchor prop.
    pub fn anchor_xz(&self) -> P2 {
        let r = self.spec.radius_m;
        if let Some([ax, az]) = self.spec.anchor {
            return self.world_xz(ax, az);
        }
        match self.spec.kind {
            // Near the front rim looking in across the centerpiece
            PocketKind::CrownScar => self.world_xz(-r * 0.13, r * 0.56),
            PocketKind::SteamingTerraces => self.world_xz(-r * 0.25, r * 0.64),
            PocketKind::PaleRotGrove => self.world_xz(r * 0.28, r * 0.44),
            PocketKind::UpdraftMonoliths => self.world_xz(2.6, 13.8),
            PocketKind::GlassOrchard => self.world_xz(-r * 0.22, -r * 0.72),
            PocketKind::WildfireScar => self.world_xz(r * 0.22, -r * self.spec.aspect * 0.52),
            // Vignettes anchor right near center
            _ => self.world_xz(0.0, 1.2),
        }
    }
}

/// One directional arm mounted on a wooden road signpost.
#[derive(Debug, Clone, engine_shelf::Keep)]
pub struct SignArm {
    pub label: String,
    pub place_id: String,
    /// Outgoing road direction in Engine yaw degrees (0 = +Z, 90 = +X).
    pub yaw_deg: f32,
    /// Real road distance (m) to that destination.
    pub distance_m: f32,
}

/// A diegetic wooden road signpost standing beside a road fork / junction.
#[derive(Debug, Clone, engine_shelf::Keep)]
pub struct Signpost {
    pub id: String,
    pub at: P2,
    pub y: f32,
    pub junction: P2,
    pub arms: Vec<SignArm>,
    /// The settlement nearest the signpost: its people made the sign.
    pub town: String,
    /// That settlement's `people`, when the map names one.
    pub people: Option<String>,
    /// It stands where the owner of the road changes: its boards name the
    /// owners, and how far the road is theirs.
    pub border: bool,
}

/// A weathered Age II Silver Concord stone milestone beside a major road.
#[derive(Debug, Clone, engine_shelf::Keep)]
pub struct Milestone {
    pub id: String,
    pub road_id: String,
    pub at: P2,
    pub y: f32,
    /// Yaw facing the road.
    pub yaw_deg: f32,
    pub near_place: String,
    pub distance_m: f32,
    pub index: u32,
}

/// Deterministic diegetic wayfinding derived from Veridia's road network.
#[derive(Debug, Clone, Default, engine_shelf::Keep)]
pub struct WayfindingPlan {
    pub signposts: Vec<Signpost>,
    pub milestones: Vec<Milestone>,
    pub flags: Vec<borders::RoadFlag>,
}

/// All planned micro-recipe pockets and wayfinding fixtures for a continent.
#[derive(Debug, Clone, Default, engine_shelf::Keep)]
pub struct PocketPlan {
    pub pockets: Vec<PlannedPocket>,
    pub blue_holes: Vec<BlueHole>,
    pub wayfinding: WayfindingPlan,
}

fn in_box(b: &[f32; 4], x: f32, z: f32) -> bool {
    x >= b[0] && z >= b[1] && x <= b[2] && z <= b[3]
}

use crate::world::{dist, dist2};

fn yaw_deg_of(dx: f32, dz: f32) -> f32 {
    flat::yaw_of([dx, dz]).rem_euclid(360.0)
}

impl PocketPlan {
    /// Load `data/world/<continent>/pockets.json` and plan pockets + wayfinding
    /// against an un-pocketed [`Continent`]. Returns an empty plan if the
    /// continent has no `pockets.json`.
    pub fn load(data: &Path, continent_id: &str, c: &Continent) -> Result<PocketPlan, AreaError> {
        let path = data
            .join("world")
            .join(continent_id.to_lowercase())
            .join("pockets.json");
        if !path.exists() {
            return Ok(PocketPlan::default());
        }
        let file: PocketsFile = crate::read(&path)?;
        let spec = file.wayfinding.clone();
        let mut plan = Self::plan(file, c);
        plan.mark_owners(c, &crate::life::roads::Roads::load(data, &c.map)?, &spec)?;
        Ok(plan)
    }

    /// Plan pockets and deterministic road wayfinding against `c`.
    pub fn plan(file: PocketsFile, c: &Continent) -> PocketPlan {
        let mut pockets = Vec::with_capacity(file.pockets.len());
        for spec in file.pockets {
            let shaped = match spec.terrain {
                PocketTerrain::Pad { .. } | PocketTerrain::Bowl { .. } => {
                    spec.radius_m * BANK / 1.28
                }
                _ => spec.radius_m,
            };
            let reach = shaped.max(spec.ground.clear_trees_m) * spec.aspect.max(1.0) * 1.28;
            let bbox = [
                spec.at[0] - reach,
                spec.at[1] - reach,
                spec.at[0] + reach,
                spec.at[1] + reach,
            ];
            let center_y = c.height(spec.at[0], spec.at[1]);
            let recipe = c.recipes.recipes.get(c.rock_region(spec.at[0], spec.at[1]));
            let rock = recipe
                .and_then(|r| r.as_ref())
                .map_or_else(String::new, |r| r.ground.cliff.set.clone());
            pockets.push(PlannedPocket {
                spec,
                center_y,
                bbox,
                rock,
            });
        }
        let wayfinding = plan_wayfinding(c, &pockets, &file.wayfinding);
        PocketPlan {
            blue_holes: file.blue_holes,
            pockets,
            wayfinding,
        }
    }

    /// Find a planned pocket by its id.
    pub fn find(&self, id: &str) -> Option<&PlannedPocket> {
        self.pockets.iter().find(|p| p.spec.id == id)
    }

    /// Shape terrain height `h` at `(x, z)` across all pockets.
    pub fn shape_height(&self, x: f32, z: f32, mut h: f32) -> f32 {
        for p in &self.pockets {
            h = p.shape_height(x, z, h);
        }
        for hole in &self.blue_holes {
            if (x - hole.at[0]).abs() < hole.radius_m && (z - hole.at[1]).abs() < hole.radius_m {
                let r = dist([x, z], hole.at) / hole.radius_m;
                h -= hole.drop_m * (1. - smoothstep(0.35, 1., r));
            }
        }
        h
    }

    /// Ground paint role & ragged blend weight (`0..1`) at `(x, z)`.
    pub fn paint_at(&self, x: f32, z: f32) -> Option<(PocketPaint, f32)> {
        let mut best: Option<(PocketPaint, f32)> = None;
        for p in &self.pockets {
            if !in_box(&p.bbox, x, z) {
                continue;
            }
            let u = p.norm_dist(x, z);
            if u >= 1.0 {
                continue;
            }
            let n = fbm2(p.spec.seed ^ 0xA17B, x * 0.22, z * 0.22, 2) * 0.16;
            let mut w = match p.spec.kind {
                // Wind-scoured alkali basin: soft organic FBM transition into surrounding
                // red steppe earth so it reads as a natural salt flat, never a paved plaza.
                PocketKind::GlassOrchard => {
                    let drift = fbm2(p.spec.seed ^ 0xA14A, x * 0.085, z * 0.085, 3);
                    let edge = 1.0 - smoothstep(0.52, 0.96, u + n + drift * 0.14);
                    let rim_dust = smoothstep(0.45, 0.85, u);
                    let dust_mod = 1.0 - rim_dust * (0.28 * (0.5 - drift * 0.5)).clamp(0.0, 0.30);
                    edge * p.spec.ground.paint_strength * dust_mod
                }
                _ => (1.0 - smoothstep(0.62, 0.98, u + n)) * p.spec.ground.paint_strength,
            };
            w = w.clamp(0.0, 1.0);
            if w > 0.01 && best.is_none_or(|(_, bw)| w > bw) {
                best = Some((p.spec.ground.paint, w));
            }
        }
        best
    }

    /// Whether wild trees and rocks should be cleared at `(x, z)`.
    pub fn clear_trees(&self, x: f32, z: f32) -> bool {
        for p in &self.pockets {
            if !in_box(&p.bbox, x, z) {
                continue;
            }
            let clear_r = if p.spec.ground.clear_trees_m > 0.0 {
                p.spec.ground.clear_trees_m
            } else {
                p.spec.radius_m
            };
            let aspect = p.spec.aspect.max(1.0);
            let (lx, lz) = p.local(x, z);
            let u = (lx / clear_r).hypot(lz / (clear_r * aspect));
            if u < 1.0 {
                return true;
            }
        }
        // Also keep a tight clear halo around signposts and milestones so a
        // random pine tree never sprouts through a wooden signpost.
        for s in &self.wayfinding.signposts {
            if dist2([x, z], s.at) < 4.5 * 4.5 {
                return true;
            }
        }
        for m in &self.wayfinding.milestones {
            if dist2([x, z], m.at) < 3.0 * 3.0 {
                return true;
            }
        }
        false
    }

    /// Multiplier (`0..1`) on ground-cover greenness at `(x, z)`.
    pub fn grass_factor(&self, x: f32, z: f32) -> f32 {
        let mut factor = 1.0f32;
        for p in &self.pockets {
            if p.spec.ground.suppress_grass <= 0.0 || !in_box(&p.bbox, x, z) {
                continue;
            }
            let u = p.norm_dist(x, z);
            if u < 1.0 {
                let k = (1.0 - smoothstep(0.58, 0.98, u)) * p.spec.ground.suppress_grass;
                factor = factor.min((1.0 - k).clamp(0.0, 1.0));
            }
        }
        factor
    }

    /// Multiplier (`0..1`) on tall wild grass/wildflowers at `(x, z)`.
    pub fn wild_factor(&self, x: f32, z: f32) -> f32 {
        let mut factor = 1.0f32;
        for p in &self.pockets {
            if p.spec.ground.suppress_wild <= 0.0 || !in_box(&p.bbox, x, z) {
                continue;
            }
            let u = p.norm_dist(x, z);
            if u < 1.0 {
                let k = (1.0 - smoothstep(0.58, 0.98, u)) * p.spec.ground.suppress_wild;
                factor = factor.min((1.0 - k).clamp(0.0, 1.0));
            }
        }
        factor
    }

    /// Whether voxel cliff extrusion should be suppressed at `(x, z)`.
    pub fn suppress_cliffs(&self, x: f32, z: f32) -> bool {
        for p in &self.pockets {
            if !p.spec.ground.suppress_cliffs || !in_box(&p.bbox, x, z) {
                continue;
            }
            if p.norm_dist(x, z) < 1.05 {
                return true;
            }
        }
        false
    }

    /// Strongest local pocket atmosphere and its smooth blend weight (`0..1`) at `(x, z)`.
    pub fn air_at(&self, x: f32, z: f32) -> Option<(&PocketAir, f32)> {
        let mut best: Option<(&PocketAir, f32)> = None;
        for p in &self.pockets {
            let Some(air) = p.spec.air.as_ref() else {
                continue;
            };
            let reach = air.reach_m.max(p.spec.radius_m * 1.4);
            let d = dist([x, z], p.spec.at);
            if d >= reach {
                continue;
            }
            let inner = p.spec.radius_m * 0.55;
            let w = 1.0 - smoothstep(inner, reach, d);
            if w > 0.01 && best.is_none_or(|(_, bw)| w > bw) {
                best = Some((air, w));
            }
        }
        best
    }

    /// Optional local water tint override `(light.json water key, 0..1 blend weight)`
    /// near water-bearing pockets that need their own optical look (such as
    /// `PaleRotGrove`'s murky dark-brown still peat pool inside Pineward March).
    pub fn water_tint_at(&self, x: f32, z: f32) -> Option<(&'static str, f32)> {
        let mut best: Option<(&'static str, f32)> = None;
        for p in &self.pockets {
            let key = match p.spec.kind {
                PocketKind::PaleRotGrove => "pale_rot_grove",
                _ => continue,
            };
            let reach = p.spec.radius_m * 2.4;
            let d = dist([x, z], p.spec.at);
            if d >= reach {
                continue;
            }
            let inner = p.spec.radius_m * 1.35;
            let w = 1.0 - smoothstep(inner, reach, d);
            if w > 0.01 && best.is_none_or(|(_, bw)| w > bw) {
                best = Some((key, w));
            }
        }
        best
    }

    /// Water surface height inside water-bearing pockets (`CrownScar` crater lake,
    /// `SteamingTerraces` stepped hot springs, `PaleRotGrove` hollow floor pool),
    /// wired into `Land::water_level` so Engine's real `Water` simulation draws
    /// ripples, sky reflection, depth absorption, and wet shorelines.
    pub fn water_level(&self, x: f32, z: f32) -> Option<f32> {
        for p in &self.pockets {
            if !in_box(&p.bbox, x, z) {
                continue;
            }
            match p.spec.kind {
                PocketKind::CrownScar => {
                    if p.norm_dist(x, z) < 0.62 {
                        return Some(p.crown_water_y());
                    }
                }
                PocketKind::SteamingTerraces => {
                    let (lx, lz) = p.local(x, z);
                    for (bi, b) in p.terrace_basins().into_iter().enumerate() {
                        let rx = (lx - b.local[0]) / b.radii[0];
                        let rz = (lz - b.local[1]) / b.radii[1];
                        let ang = rz.atan2(rx);
                        let scallop = 1.0 + 0.06 * (ang * 3.0 + bi as f32 * 1.1).sin();
                        let e = rx.hypot(rz) / scallop;
                        if e < 0.96 {
                            return Some(b.water_y);
                        }
                    }
                }
                PocketKind::PaleRotGrove => {
                    if p.norm_dist(x, z) < 0.36 {
                        return Some(p.hollow_water_y());
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// Canonical elevated perch points within `radius_m` of `at`.
    pub fn perches_near(
        &self,
        at: P2,
        radius_m: f32,
        height: &dyn Fn(f32, f32) -> f32,
    ) -> Vec<PerchPoint> {
        let mut out = Vec::new();
        for p in &self.pockets {
            if dist(at, p.spec.at) <= radius_m + p.spec.radius_m * p.spec.aspect.max(1.0) {
                for perch in p.perches(height) {
                    if dist(at, [perch.at[0], perch.at[2]]) <= radius_m {
                        out.push(perch);
                    }
                }
            }
        }
        out
    }
}

// ---------------------------------------------------------------- wayfinding

/// Returns whether `(x, z)` is clear for a roadside wayfinding fixture.
fn wayfinding_clear(
    c: &Continent,
    pockets: &[PlannedPocket],
    spec: &WayfindingSpec,
    at: P2,
    min_road_edge_m: f32,
) -> bool {
    if c.patch_at(at[0], at[1]).is_some() || c.outside_patch(at[0], at[1]) < 15.0 {
        return false;
    }
    if c.coast_distance(at[0], at[1]) < 25.0 {
        return false;
    }
    let h = c.height(at[0], at[1]);
    if h < 1.2 || c.water_level(at[0], at[1]).is_some_and(|w| w > h - 0.6) {
        return false;
    }
    if c.slope(at[0], at[1]) > 0.48 {
        return false;
    }
    // Must stay off every road carriageway.
    if c.road_at(at[0], at[1])
        .is_some_and(|r| r.distance < r.width_m * 0.5 + min_road_edge_m)
    {
        return false;
    }
    // Clear of rivers, bridges, and fords.
    if c.river_at(at[0], at[1])
        .is_some_and(|r| r.distance < r.width_m * 0.5 + spec.river_clear_m)
    {
        return false;
    }
    // Clear of settlements & major dungeon footprints.
    for p in &c.map.places {
        if matches!(p.kind.as_str(), "settlement" | "dungeon") {
            let r = p.footprint_m.unwrap_or(50.0) + spec.settlement_clear_m;
            if dist(at, p.at) < r {
                return false;
            }
        }
    }
    // Clear of authored pockets.
    for p in pockets {
        if dist(at, p.spec.at) < p.spec.radius_m * p.spec.aspect.max(1.0) + 6.0 {
            return false;
        }
    }
    true
}

/// Build road-graph distances from a starting road node to find real road
/// distances along each outgoing branch to named Veridia places.
struct RoadGraph {
    nodes: Vec<P2>,
    road_of: Vec<usize>,
    edges: Vec<Vec<(usize, f32)>>,
}

impl RoadGraph {
    fn build(c: &Continent) -> Self {
        let mut nodes = vec![];
        let mut road_of = vec![];
        let mut start = vec![];
        for (ri, r) in c.roads.iter().enumerate() {
            start.push(nodes.len());
            nodes.extend_from_slice(&r.line);
            road_of.extend(std::iter::repeat_n(ri, r.line.len()));
        }
        let mut edges = vec![vec![]; nodes.len()];
        for (ri, r) in c.roads.iter().enumerate() {
            for k in 1..r.line.len() {
                let (a, b) = (start[ri] + k - 1, start[ri] + k);
                let w = dist(nodes[a], nodes[b]);
                edges[a].push((b, w));
                edges[b].push((a, w));
            }
        }
        // Connect roads that meet within 25 m (same rule as Continent::route).
        for ri in 0..c.roads.len() {
            for rj in ri + 1..c.roads.len() {
                for (a, pa) in c.roads[ri].line.iter().enumerate() {
                    for (b, pb) in c.roads[rj].line.iter().enumerate() {
                        let w = dist(*pa, *pb);
                        if w < 25.0 {
                            edges[start[ri] + a].push((start[rj] + b, w));
                            edges[start[rj] + b].push((start[ri] + a, w));
                        }
                    }
                }
            }
        }
        RoadGraph {
            nodes,
            road_of,
            edges,
        }
    }

    fn nearest_on_road(&self, ri: usize, p: P2) -> Option<usize> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|&(i, _)| self.road_of[i] == ri)
            .min_by(|&(_, pa), &(_, pb)| dist(*pa, p).total_cmp(&dist(*pb, p)))
            .map(|(i, _)| i)
    }

    /// Shortest road distance from `start_node` to every node (blocking
    /// `blocked_at` within 35 m so a branch only looks forward along itself).
    fn nearest_place_along(
        &self,
        start_node: usize,
        junction: P2,
        places: &[(String, String, P2, f32)],
    ) -> Option<(String, String, f32)> {
        #[derive(PartialEq)]
        struct Q(f32, usize);
        impl Eq for Q {}
        impl PartialOrd for Q {
            fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
                Some(self.cmp(o))
            }
        }
        impl Ord for Q {
            fn cmp(&self, o: &Self) -> Ordering {
                o.0.total_cmp(&self.0)
            }
        }
        let mut d = vec![f32::MAX; self.nodes.len()];
        let mut heap = BinaryHeap::new();
        d[start_node] = dist(junction, self.nodes[start_node]);
        heap.push(Q(d[start_node], start_node));
        let mut best: Option<(f32, usize)> = None;
        while let Some(Q(dn, n)) = heap.pop() {
            if dn > d[n] || best.is_some_and(|(bd, _)| dn > bd) {
                continue;
            }
            // Check if this road node arrives at a named place (excluding any
            // place right on top of the junction itself).
            for (pi, (_, _, pat, fp)) in places.iter().enumerate() {
                if dist(junction, *pat) < fp + 80.0 {
                    continue;
                }
                if dist(self.nodes[n], *pat) <= fp + 95.0 {
                    let total = dn + dist(self.nodes[n], *pat) * 0.5;
                    if best.is_none_or(|(bd, _)| total < bd) {
                        best = Some((total, pi));
                    }
                }
            }
            for &(m, w) in &self.edges[n] {
                // Do not loop back through the junction we just left.
                if dn > 20.0 && dist(self.nodes[m], junction) < 30.0 {
                    continue;
                }
                let nd = dn + w;
                if nd < d[m] {
                    d[m] = nd;
                    heap.push(Q(nd, m));
                }
            }
        }
        best.map(|(dist_m, pi)| {
            let (id, name, _, _) = &places[pi];
            (id.clone(), name.clone(), dist_m)
        })
    }
}

/// The settlement nearest `at` and the people the map says live there.
pub fn nearest_folk(c: &Continent, at: P2) -> (String, Option<String>) {
    c.map
        .places
        .iter()
        .filter(|p| p.kind == "settlement")
        .min_by(|a, b| dist(a.at, at).total_cmp(&dist(b.at, at)))
        .map_or((String::new(), None), |p| (p.id.clone(), p.people.clone()))
}

/// The places a signpost may name: settlements, way-spires, dungeons and
/// star circles, with their footprints.
fn named_places(c: &Continent) -> Vec<(String, String, P2, f32)> {
    c.map
        .places
        .iter()
        .filter(|p| {
            matches!(
                p.kind.as_str(),
                "settlement" | "way_spire" | "dungeon" | "star_circle"
            )
        })
        .map(|p| {
            (
                p.id.clone(),
                p.name.clone(),
                p.at,
                p.footprint_m.unwrap_or(40.0),
            )
        })
        .collect()
}

/// A signpost standing at `at` beside one road or more, its arms down each
/// way; none when no road with a named place along it passes within 30 m.
fn roadside_sign(
    c: &Continent,
    graph: &RoadGraph,
    named_places: &[(String, String, P2, f32)],
    id: String,
    at: P2,
) -> Option<Signpost> {
    let arms = sign_arms(c, graph, named_places, at, 1);
    if arms.is_empty() {
        return None;
    }
    let (town, people) = nearest_folk(c, at);
    Some(Signpost {
        id,
        at,
        y: c.height(at[0], at[1]),
        junction: at,
        arms,
        town,
        people,
        border: false,
    })
}

/// A lettered signpost that something other than the wayfinding plan puts
/// down (a camp at a crossroads): arms down the roads beside `at`, made by
/// the people of the nearest settlement. None when no road passes by.
pub fn signpost_at(c: &Continent, id: impl Into<String>, at: P2) -> Option<Signpost> {
    roadside_sign(c, &RoadGraph::build(c), &named_places(c), id.into(), at)
}

/// The ways leaving `jpt` (roads within 30 m of it, one step ~45 m along
/// each) and, down each, the nearest named place by road: the arms of a
/// signpost standing there, nearest first, at most four.
fn sign_arms(
    c: &Continent,
    graph: &RoadGraph,
    named_places: &[(String, String, P2, f32)],
    jpt: P2,
    min_ways: usize,
) -> Vec<SignArm> {
    let mut branches: Vec<(usize, P2, f32)> = vec![];
    for (ri, road) in c.roads.iter().enumerate() {
        let Some((k, d_min)) = road
            .line
            .iter()
            .enumerate()
            .map(|(k, p)| (k, dist(*p, jpt)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            continue;
        };
        if d_min > 30.0 {
            continue;
        }
        for dir in [-1isize, 1isize] {
            let mut acc = 0.0f32;
            let mut idx = k as isize;
            while acc < 48.0 {
                let next = idx + dir;
                if next < 0 || next >= road.line.len() as isize {
                    break;
                }
                acc += dist(road.line[idx as usize], road.line[next as usize]);
                idx = next;
            }
            if acc >= 25.0 {
                let target = road.line[idx as usize];
                let yaw = yaw_deg_of(target[0] - jpt[0], target[1] - jpt[1]);
                // Deduplicate nearly identical bearings.
                let dup = branches.iter().any(|&(_, _, by)| {
                    let mut diff = (yaw - by).abs();
                    if diff > 180.0 {
                        diff = 360.0 - diff;
                    }
                    diff < 28.0
                });
                if !dup {
                    branches.push((ri, target, yaw));
                }
            }
        }
    }
    if branches.len() < min_ways {
        return vec![];
    }
    let mut arms: Vec<SignArm> = vec![];
    for (ri, step_pt, yaw_deg) in &branches {
        let Some(node) = graph.nearest_on_road(*ri, *step_pt) else {
            continue;
        };
        if let Some((pid, name, distance_m)) =
            graph.nearest_place_along(node, jpt, named_places)
        {
            if !arms.iter().any(|a| a.place_id == pid) {
                arms.push(SignArm {
                    label: name,
                    place_id: pid,
                    yaw_deg: *yaw_deg,
                    distance_m,
                });
            }
        }
    }
    arms.sort_by(|a, b| a.distance_m.total_cmp(&b.distance_m));
    arms.truncate(4);
    arms
}

fn plan_wayfinding(
    c: &Continent,
    pockets: &[PlannedPocket],
    spec: &WayfindingSpec,
) -> WayfindingPlan {
    let graph = RoadGraph::build(c);
    let named_places = named_places(c);

    // 1. Discover road junctions where 2+ roads meet within 25 m.
    let mut junction_pts: Vec<P2> = vec![];
    for ri in 0..c.roads.len() {
        for rj in ri + 1..c.roads.len() {
            let mut best: Option<(f32, P2)> = None;
            for pa in &c.roads[ri].line {
                for pb in &c.roads[rj].line {
                    let d = dist(*pa, *pb);
                    if d < 25.0 && best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, [(pa[0] + pb[0]) * 0.5, (pa[1] + pb[1]) * 0.5]));
                    }
                }
            }
            if let Some((_, pt)) = best {
                if !junction_pts.iter().any(|&q| dist(q, pt) < 90.0) {
                    junction_pts.push(pt);
                }
            }
        }
    }

    // 2. Build wooden signposts at each open junction (and at road exits just
    //    outside major settlements whose center is a junction).
    let mut signposts: Vec<Signpost> = vec![];
    for (ji, &jpt) in junction_pts.iter().enumerate() {
        let arms = sign_arms(c, &graph, &named_places, jpt, 2);
        if arms.is_empty() {
            continue;
        }
        // Pick a clean verge spot around the junction.
        let mut placed: Option<P2> = None;
        for &radius in &[6.0f32, 8.5, 11.5, 14.5] {
            for k in 0..16 {
                let a = k as f32 * std::f32::consts::TAU / 16.0;
                let cand = [jpt[0] + a.cos() * radius, jpt[1] + a.sin() * radius];
                if wayfinding_clear(c, pockets, spec, cand, 1.4) {
                    placed = Some(cand);
                    break;
                }
            }
            if placed.is_some() {
                break;
            }
        }
        let Some(at) = placed else {
            continue;
        };
        let (town, people) = nearest_folk(c, at);
        signposts.push(Signpost {
            id: format!("signpost_{ji}"),
            at,
            y: c.height(at[0], at[1]),
            junction: jpt,
            arms,
            town,
            people,
            border: false,
        });
    }
    // A story pocket's own signpost (`"what": "signpost"` in its dress)
    // stands where the pocket puts it and points down the roads beside it.
    for p in pockets {
        for (di, d) in p.spec.dress.iter().enumerate() {
            if d.what != SIGNPOST_DRESS {
                continue;
            }
            let at = p.world_xz(d.at[0], d.at[1]);
            let id = format!("signpost_{}_{di}", p.spec.id);
            signposts.extend(roadside_sign(c, &graph, &named_places, id, at));
        }
    }

    // 3. Place weathered Silver Concord stone milestones every ~450 m along
    //    major roads (`causeway` and `road` classes).
    let mut milestones: Vec<Milestone> = vec![];
    let spacing = spec.milestone_spacing_m.max(120.0);
    for (ri, road) in c.roads.iter().enumerate() {
        if !matches!(road.class.as_str(), "causeway" | "road") {
            continue;
        }
        let mut walked = 0.0f32;
        let mut next_mark = spacing * 0.55;
        let mut road_idx = 0u32;
        for w in road.line.windows(2) {
            let (a, b) = (w[0], w[1]);
            let seg_len = dist(a, b);
            if seg_len < 1e-3 {
                continue;
            }
            while walked + seg_len >= next_mark {
                let t = ((next_mark - walked) / seg_len).clamp(0.0, 1.0);
                let on_road = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                let (tx, tz) = ((b[0] - a[0]) / seg_len, (b[1] - a[1]) / seg_len);
                // Right/left perpendiculars to road direction.
                let side = if (ri + road_idx as usize) % 2 == 0 {
                    1.0f32
                } else {
                    -1.0f32
                };
                let off = road.width_m * 0.5 + spec.verge_offset_m;
                let mut cand = None;
                for s in [side, -side] {
                    let nx = -tz * s;
                    let nz = tx * s;
                    let p = [on_road[0] + nx * off, on_road[1] + nz * off];
                    let clear_sign = signposts.iter().all(|sp| dist(sp.at, p) > 25.0);
                    let clear_other = milestones.iter().all(|m| dist(m.at, p) > 120.0);
                    if clear_sign && clear_other && wayfinding_clear(c, pockets, spec, p, 1.4) {
                        let face_yaw = yaw_deg_of(on_road[0] - p[0], on_road[1] - p[1]);
                        cand = Some((p, face_yaw));
                        break;
                    }
                }
                if let Some((at, yaw_deg)) = cand {
                    road_idx += 1;
                    // Nearest settlement for the carved milestone distance inscription.
                    let (near_place, distance_m) = c
                        .map
                        .places
                        .iter()
                        .filter(|p| p.kind == "settlement")
                        .map(|p| (p.name.clone(), dist(at, p.at)))
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .unwrap_or_else(|| ("Valenport".into(), 500.0));
                    milestones.push(Milestone {
                        id: format!("milestone_{}_{road_idx}", road.id),
                        road_id: road.id.clone(),
                        at,
                        y: c.height(at[0], at[1]),
                        yaw_deg,
                        near_place,
                        distance_m,
                        index: road_idx,
                    });
                }
                next_mark += spacing;
            }
            walked += seg_len;
        }
    }

    WayfindingPlan { signposts, milestones, flags: vec![] }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_pocket(kind: PocketKind, terrain: PocketTerrain) -> PlannedPocket {
        let spec = PocketSpec {
            id: format!("test_{kind:?}"),
            name: "Test Pocket".into(),
            kind,
            at: [100.0, 200.0],
            radius_m: 26.0,
            aspect: 1.25,
            yaw_deg: 25.0,
            seed: 61204,
            terrain,
            ground: PocketGround {
                paint: PocketPaint::Gravel,
                paint_strength: 0.9,
                clear_trees_m: 24.0,
                suppress_grass: 0.5,
                suppress_wild: 0.5,
                suppress_cliffs: true,
            },
            air: None,
            audio: None,
            discoverable: true,
            lore: None,
            parts: Vec::new(),
            dress: Vec::new(),
            by: None,
            anchor: None,
        };
        let reach = 60.0;
        PlannedPocket {
            bbox: [100.0 - reach, 200.0 - reach, 100.0 + reach, 200.0 + reach],
            center_y: 12.0,
            spec,
            rock: String::new(),
        }
    }

    #[test]
    fn a_pad_and_a_crater_on_a_slope_run_into_the_land_without_a_steep_bank() {
        let slope = |x: f32| 12.0 + 0.4 * (x - 100.0);
        for terrain in [
            PocketTerrain::Pad { blend: 0.65 },
            PocketTerrain::Bowl { depth_m: 0.0, rim_m: 0.0 },
        ] {
            let pk = synthetic_pocket(PocketKind::CrownScar, terrain);
            let at = |x: f32, z: f32| pk.shape_height(x, z, slope(x));
            let mut steepest = 0f32;
            for i in -60..60 {
                for j in -30..30 {
                    let (x, z) = (100.0 + i as f32, 200.0 + 2.0 * j as f32);
                    steepest = steepest.max((at(x + 0.5, z) - at(x, z)).abs() / 0.5);
                }
            }
            println!("{terrain:?}: {steepest}");
            assert!(
                steepest < 1.0,
                "{terrain:?}: the bank rises by {steepest} a metre on a slope of 0.4"
            );
        }
    }

    #[test]
    fn updraft_monoliths_perches_are_elevated_above_ground() {
        let pk = synthetic_pocket(PocketKind::UpdraftMonoliths, PocketTerrain::Pad { blend: 1.0 });
        let h = |_: f32, _: f32| 12.0f32;
        let perches = pk.perches(&h);
        assert_eq!(perches.len(), 8);
        for p in &perches {
            let gy = h(p.at[0], p.at[2]);
            assert!(
                p.at[1] > gy + 2.5,
                "monolith perch y={} must sit well above ground y={gy}",
                p.at[1]
            );
            assert!(p.radius_m >= 0.7);
        }
    }

    #[test]
    fn steaming_terraces_has_seven_descending_basins() {
        let pk = synthetic_pocket(
            PocketKind::SteamingTerraces,
            PocketTerrain::Terrace {
                steps: 6,
                drop_m: 4.2,
            },
        );
        let basins = pk.terrace_basins();
        assert_eq!(basins.len(), 7);
        for w in basins.windows(2) {
            assert!(
                w[0].water_y > w[1].water_y,
                "basins must descend monotonically: {} > {}",
                w[0].water_y,
                w[1].water_y
            );
        }
    }
}
