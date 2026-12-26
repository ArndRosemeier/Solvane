//! Light and air as data (`data/looks/light.json`): per region, the hour it
//! is shown at, its clouds, the haze in the air, the colour grade and the
//! ambient occlusion. Engine-free; `main.rs` hands it to Engine.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LightFile {
    #[serde(default)]
    pub note: String,
    pub regions: BTreeMap<String, RegionLight>,
    /// The moons over every region (Engine's `MoonSpec`): Vespera and the
    /// Pale Crown (world bible 01 §2.1, 05 §2.1).
    #[serde(default)]
    pub moons: Vec<MoonLook>,
    /// The air over the continent's regions, by biome id: the dust, haze
    /// and depth each lays over the far land. Blended across region borders
    /// as the camera goes; a region without one keeps the light's own.
    #[serde(default)]
    pub air: BTreeMap<String, Air>,
    /// The water of the continent's regions, by biome id (a fen's peat-brown
    /// pools). Blended across region borders as the camera goes; a region
    /// without one has Engine's clear lake water.
    #[serde(default)]
    pub water: BTreeMap<String, WaterTint>,
    /// A region's own turn of the grade, by biome id (a fen's cold, dim,
    /// grey light), laid on the light's grade where the camera is and
    /// blended across region borders.
    #[serde(default)]
    pub grade_shift: BTreeMap<String, GradeShift>,
    /// Mist lying low over a region's ground, by biome id (a fen's mist
    /// banks over the pools): drawn as Engine local fogs round the camera.
    #[serde(default)]
    pub mist: BTreeMap<String, Mist>,
    /// Snow lying on what stands in a region (trees, rocks, roofs, camps),
    /// by biome id. The ground's own snow is the recipe's `snow` set.
    #[serde(default)]
    pub snow: BTreeMap<String, Snow>,
}

/// Snow on a region's trees, rocks and roofs ([`LightFile::snow`]).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snow {
    /// How much lies on it, 0 bare to 1 deep.
    pub amount: f32,
    /// Only on high land: where it starts and where it lies in full, metres
    /// of ground height (left out: from the sea up).
    #[serde(default)]
    pub above_m: Option<[f32; 2]>,
}

/// Lays the regions' snow round the camera (Engine's `SnowCover`): a map of
/// how much lies where, made again when the camera leaves its middle.
#[derive(Debug, Default)]
pub struct SnowFollow {
    regions: BTreeMap<String, Snow>,
    map: Option<engine::prelude::SnowCover>,
}

/// The points of the snow's map lie this far apart, metres.
const SNOW_CELL_M: f32 = 224.0;
/// The camera this far below the land is in a cave: no snow falls there.
const SNOW_DEEP_M: f32 = 8.0;

impl SnowFollow {
    pub fn new(regions: BTreeMap<String, Snow>) -> Self {
        Self { regions, map: None }
    }

    /// How much snow lies on what stands at a point.
    fn at(&self, c: &solvane_areas::continent::Continent, x: f32, z: f32) -> f32 {
        let lies = |(r, w): (usize, f32)| {
            let snow = self.regions.get(&c.map.regions[r].biome)?;
            let high = snow.above_m.map_or(1.0, |[from, full]| {
                ((c.height(x, z) - from) / (full - from).max(1.0)).clamp(0.0, 1.0)
            });
            Some(snow.amount * w * high)
        };
        let sum: f32 = c.regions_at(x, z).into_iter().filter_map(lies).sum();
        sum.clamp(0.0, 1.0)
    }

    pub fn follow(
        &mut self,
        world: &mut engine::prelude::World,
        c: &solvane_areas::continent::Continent,
        eye: engine::prelude::Vec3,
    ) -> engine::prelude::EngineResult<()> {
        if self.regions.is_empty() {
            return Ok(());
        }
        let map = match self.map {
            Some(map) if map.reaches(eye) => map,
            _ => engine::prelude::SnowCover::around(eye, SNOW_CELL_M, |x, z| self.at(c, x, z))?,
        };
        self.map = Some(map);
        // None over bare land, so it costs nothing there.
        let shown = !map.is_bare() && eye.y >= c.height(eye.x, eye.z) - SNOW_DEEP_M;
        world.set_snow_cover(Some(map).filter(|_| shown));
        Ok(())
    }
}

/// Mist banks round the camera ([`LightFile::mist`]): a 3 x 3 of Engine
/// local fogs, a tile each, laid low on the ground and as thick as the
/// regions there want; moved only when the camera crosses into a new tile.
#[derive(Debug, Default)]
pub struct MistFollow {
    tile: Option<(i32, i32)>,
    fogs: Vec<engine::local_fog::LocalFogId>,
}

/// A mist tile's size, metres.
const MIST_TILE_M: f32 = 160.0;

impl MistFollow {
    pub fn follow(
        &mut self,
        world: &mut engine::prelude::World,
        c: &solvane_areas::continent::Continent,
        mists: &BTreeMap<String, Mist>,
        eye: engine::prelude::Vec3,
    ) -> engine::prelude::EngineResult<()> {
        if mists.is_empty() {
            return Ok(());
        }
        let tile = (
            (eye.x / MIST_TILE_M).floor() as i32,
            (eye.z / MIST_TILE_M).floor() as i32,
        );
        if self.tile == Some(tile) {
            return Ok(());
        }
        self.tile = Some(tile);
        for id in self.fogs.drain(..) {
            world.local_fog_mut().remove(id);
        }
        for dz in -1..=1 {
            for dx in -1..=1 {
                let cx = (tile.0 + dx) as f32 * MIST_TILE_M + MIST_TILE_M * 0.5;
                let cz = (tile.1 + dz) as f32 * MIST_TILE_M + MIST_TILE_M * 0.5;
                // The regions' mists there, mixed by weight.
                let (mut w, mut m) = (0.0f32, None::<Mist>);
                for (r, k) in c.regions_at(cx, cz) {
                    if let Some(x) = mists.get(&c.map.regions[r].biome) {
                        w += k;
                        if m.is_none() {
                            m = Some(*x);
                        }
                    }
                }
                let Some(m) = m.filter(|_| w > 0.05) else {
                    continue;
                };
                // Lying on the lowest ground of the tile (the pools).
                let mut low = f32::MAX;
                for j in 0..5 {
                    for i in 0..5 {
                        let x = cx + (i as f32 - 2.0) * MIST_TILE_M * 0.22;
                        let z = cz + (j as f32 - 2.0) * MIST_TILE_M * 0.22;
                        low = low.min(c.water_level(x, z).unwrap_or(f32::MAX).min(c.height(x, z)));
                    }
                }
                let fog = engine::local_fog::LocalFog::ground_mist(
                    (cx, low - 0.5 + m.depth_m * 0.5, cz),
                    (MIST_TILE_M + 12.0, m.depth_m, MIST_TILE_M + 12.0),
                )
                .density(m.density)
                .falloff(m.falloff_m)
                .patchiness(m.patchiness)
                .patch_size(m.patch_m)
                .edge(8.0)
                .color(engine::prelude::rgb(m.color[0], m.color[1], m.color[2]))
                .opacity(w.min(1.0))
                .seed(((tile.0 + dx) * 73 + (tile.1 + dz) * 151) as u32);
                self.fogs.push(world.local_fog_mut().spawn(fog)?);
            }
        }
        Ok(())
    }
}

/// A turn of the grade for one region ([`LightFile::grade_shift`]).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GradeShift {
    /// Stops added to the exposure (negative: dimmer).
    #[serde(default)]
    pub exposure: f32,
    /// Added to the temperature (negative: colder).
    #[serde(default)]
    pub temperature: f32,
    /// Times the saturation.
    #[serde(default = "one")]
    pub saturation: f32,
    /// Times the contrast.
    #[serde(default = "one")]
    pub contrast: f32,
    /// Times the shadows' and the highlights' colour.
    #[serde(default = "ones")]
    pub shadows: [f32; 3],
    #[serde(default = "ones")]
    pub highlights: [f32; 3],
}

fn ones() -> [f32; 3] {
    [1.0; 3]
}

impl GradeShift {
    pub const NONE: GradeShift = GradeShift {
        exposure: 0.0,
        temperature: 0.0,
        saturation: 1.0,
        contrast: 1.0,
        shadows: [1.0; 3],
        highlights: [1.0; 3],
    };

    /// Several regions' shifts mixed by weight (`None`: no shift).
    pub fn mix<'a>(parts: impl IntoIterator<Item = (Option<&'a GradeShift>, f32)>) -> GradeShift {
        let mut out = GradeShift::NONE;
        let mut w = 0.0;
        let mut acc = [0.0f32; 10];
        for (s, k) in parts {
            if k <= 0.0 {
                continue;
            }
            let s = s.unwrap_or(&GradeShift::NONE);
            w += k;
            let v = [
                s.exposure,
                s.temperature,
                s.saturation,
                s.contrast,
                s.shadows[0],
                s.shadows[1],
                s.shadows[2],
                s.highlights[0],
                s.highlights[1],
                s.highlights[2],
            ];
            for i in 0..10 {
                acc[i] += k * v[i];
            }
        }
        if w > 0.0 {
            let a = acc.map(|v| v / w);
            out = GradeShift {
                exposure: a[0],
                temperature: a[1],
                saturation: a[2],
                contrast: a[3],
                shadows: [a[4], a[5], a[6]],
                highlights: [a[7], a[8], a[9]],
            };
        }
        out
    }
}

/// Mist lying low over a region ([`LightFile::mist`]).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mist {
    /// Light lost per metre where it is thickest (Engine `LocalFog::density`).
    pub density: f32,
    /// How deep it lies, metres (the fog boxes' height).
    pub depth_m: f32,
    /// Metres over which it thins going up.
    pub falloff_m: f32,
    /// 0 even .. 1 drifting banks with clear gaps.
    pub patchiness: f32,
    /// The banks' size, metres.
    pub patch_m: f32,
    /// Its colour where light falls on it (sRGB).
    pub color: [u8; 3],
}

/// Engine's `WaterLook`, as data.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaterTint {
    /// Light lost per metre for red, green and blue (1/m): high for murky
    /// water one cannot see into.
    pub absorption: [f32; 3],
    /// Light scattered back per metre (1/m), as a colour: the hue of the
    /// water's body.
    pub scatter: [f32; 3],
    pub roughness: f32,
    pub ripples: f32,
    pub ripple_length_m: f32,
    pub refraction: f32,
    pub foam: f32,
    pub caustics: f32,
    /// How strongly sunbeams show under water (1 = as its scatter has it).
    #[serde(default = "one")]
    pub beams: f32,
    /// How many times stronger the moon's beams show in it by night, when
    /// the sun's own strength would leave them unseen.
    #[serde(default = "one")]
    pub moonbeams: f32,
    /// How strongly the surface mirrors the sky (1 = clean water; lower for
    /// scummy bog pools whose own murky colour shows).
    #[serde(default = "one")]
    pub reflections: f32,
}

impl WaterTint {
    /// The entry of the light file's `water` for the rivers, brooks and
    /// lakes of every region that has no water of its own there.
    pub const FRESH: &'static str = "fresh";

    pub fn of(l: &engine::water::WaterLook) -> Self {
        WaterTint {
            absorption: l.absorption,
            scatter: l.scatter,
            roughness: l.roughness,
            ripples: l.ripples,
            ripple_length_m: l.ripple_length_m,
            refraction: l.refraction,
            foam: l.foam,
            caustics: l.caustics,
            beams: l.beams,
            moonbeams: 1.0,
            reflections: l.reflections,
        }
    }

    pub fn look(&self) -> engine::water::WaterLook {
        engine::water::WaterLook {
            absorption: self.absorption,
            scatter: self.scatter,
            roughness: self.roughness,
            ripples: self.ripples,
            ripple_length_m: self.ripple_length_m,
            refraction: self.refraction,
            foam: self.foam,
            caustics: self.caustics,
            beams: self.beams,
            reflections: self.reflections,
        }
    }

    /// Several regions' water mixed by weight (`None`: Engine's lake water).
    /// Absorption and scatter mix in log space, so a little murk does not
    /// cloud a clear lake.
    pub fn mix<'a>(parts: impl IntoIterator<Item = (Option<&'a WaterTint>, f32)>) -> WaterTint {
        let lake = WaterTint::of(&engine::water::WaterLook::lake());
        let (mut w, mut ab, mut sc, mut rest) = (0.0f32, [0.0f32; 3], [0.0f32; 3], [0.0f32; 9]);
        for (t, k) in parts {
            if k <= 0.0 {
                continue;
            }
            let t = t.unwrap_or(&lake);
            w += k;
            for i in 0..3 {
                ab[i] += k * t.absorption[i].max(1e-4).ln();
                sc[i] += k * t.scatter[i].max(1e-5).ln();
            }
            let r = [
                t.roughness,
                t.ripples,
                t.ripple_length_m,
                t.refraction,
                t.foam,
                t.caustics,
                t.reflections,
                t.beams,
                t.moonbeams,
            ];
            for i in 0..rest.len() {
                rest[i] += k * r[i];
            }
        }
        if w <= 0.0 {
            return lake;
        }
        WaterTint {
            absorption: ab.map(|v| (v / w).exp()),
            scatter: sc.map(|v| (v / w).exp()),
            roughness: rest[0] / w,
            ripples: rest[1] / w,
            ripple_length_m: rest[2] / w,
            refraction: rest[3] / w,
            foam: rest[4] / w,
            caustics: rest[5] / w,
            reflections: rest[6] / w,
            beams: rest[7] / w,
            moonbeams: rest[8] / w,
        }
    }

    /// Gives the water window the water of the regions round the camera
    /// (`parts`: biome id and weight), when it changed enough to see.
    pub fn follow<'a>(
        world: &mut engine::prelude::World,
        waters: &BTreeMap<String, WaterTint>,
        parts: impl IntoIterator<Item = (&'a str, f32)>,
    ) {
        Self::follow_with_override(world, waters, parts, None);
    }

    /// Same as [`Self::follow`], smoothly blending a local pocket water override
    /// `(key, 0..1 weight)` on top of the regional biome water mix.
    pub fn follow_with_override<'a>(
        world: &mut engine::prelude::World,
        waters: &BTreeMap<String, WaterTint>,
        parts: impl IntoIterator<Item = (&'a str, f32)>,
        local: Option<(&'a str, f32)>,
    ) {
        if waters.is_empty() {
            return;
        }
        let ow = local.map_or(0.0, |(_, w)| w.clamp(0.0, 1.0));
        let keep = (1.0 - ow).max(0.0);
        let mut mixed: Vec<(Option<&WaterTint>, f32)> = parts
            .into_iter()
            .map(|(id, w)| (waters.get(id), w * keep))
            .collect();
        if let Some((key, _)) = local {
            if ow > 0.001 {
                mixed.push((waters.get(key), ow));
            }
        }
        let mut want = WaterTint::mix(mixed.iter().copied());
        let night = world.physical_sky().map_or(0.0, |s| 1.0 - crate::ambient::daylight(s.hour));
        want.beams *= 1.0 + (want.moonbeams - 1.0) * night;
        // Rivers, brooks and lakes have a colour of their own where a region
        // names none.
        let fresh = waters.get(Self::FRESH);
        let inland = WaterTint::mix(mixed.into_iter().map(|(t, w)| (t.or(fresh), w)));
        if let Some(water) = world.water_mut() {
            let now = water.inland().map(|b| WaterTint {
                absorption: b.absorption,
                scatter: b.scatter,
                ..want
            });
            let same = WaterTint::of(water.look()).near(&want)
                && now.is_some_and(|b| b.near(&WaterTint { absorption: inland.absorption, scatter: inland.scatter, ..want }));
            if !same {
                water.set_look(want.look());
                water.set_inland(Some(inland.look().body()));
            }
        }
    }

    /// Close enough to `other` that Engine need not be told.
    pub fn near(&self, other: &WaterTint) -> bool {
        let rel = |a: f32, b: f32| (a - b).abs() / a.abs().max(b.abs()).max(1e-3);
        (0..3).all(|i| {
            rel(self.absorption[i], other.absorption[i]) < 0.02
                && rel(self.scatter[i], other.scatter[i]) < 0.02
        }) && (self.caustics - other.caustics).abs() < 0.02
            && (self.beams - other.beams).abs() < 0.02
            && (self.refraction - other.refraction).abs() < 0.02
    }
}

/// Engine's `MoonSpec`, as data.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoonLook {
    pub id: String,
    #[serde(default)]
    pub note: String,
    /// Disc size, times the usual moon.
    pub size: f32,
    /// World days from one new moon to the next.
    pub period_days: f32,
    /// Where in its cycle it stands on world day 0 (0 new, 0.5 full).
    pub phase: f32,
    /// Its path turned about the east-west line, degrees (+ towards the north).
    #[serde(default)]
    pub tilt_deg: f32,
    #[serde(default = "one")]
    pub brightness: f32,
    /// Surface colour (sRGB 0..255).
    pub color: [u8; 3],
    /// 0 whole .. 1 split, chunks off its rim.
    #[serde(default)]
    pub cracks: f32,
    /// The debris ribbon along its path: density 0..1 and width (degrees).
    #[serde(default)]
    pub debris: Option<[f32; 2]>,
    /// How bright its disc and debris are drawn, apart from the light it
    /// throws on the land (`brightness`).
    #[serde(default = "one")]
    pub shine: f32,
    /// A broken moon's core still burning, 0..1: light through its fissures
    /// and torn side, and a halo (sky only, it lights nothing on the land).
    #[serde(default)]
    pub glow: f32,
    /// Colour of that light (sRGB 0..255).
    #[serde(default = "core_white")]
    pub glow_color: [u8; 3],
    /// A stream of rubble pouring from the torn side along the debris
    /// ribbon, drifting away and tumbling, 0..1 (needs `debris`).
    #[serde(default)]
    pub shed: f32,
}

fn core_white() -> [u8; 3] {
    [190, 215, 255]
}

fn one() -> f32 {
    1.0
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionLight {
    #[serde(default)]
    pub note: String,
    /// Hour of the day, 0..24.
    pub hour: f32,
    pub clouds: Clouds,
    /// Haze in the air, 0 (clear to the horizon) .. 1 (fog).
    pub air: f32,
    pub grade: Grade,
    pub ambient_occlusion: Ao,
    /// Physically based air (Engine's `Atmosphere`); without it the sky is
    /// Engine's analytic one and `air` is plain fog.
    #[serde(default)]
    pub atmosphere: Option<Air>,
    /// Volumetric clouds (Engine's `VolumetricClouds`); without them the
    /// sky draws its flat cloud layer. Cover and density are `clouds`.
    #[serde(default)]
    pub cloud_shapes: Option<CloudShapes>,
}

/// Engine's `VolumetricClouds`, as data.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloudShapes {
    /// Cloud bases above the ground, metres.
    pub bottom_m: f32,
    /// Depth of the cloud shell, metres.
    pub thickness_m: f32,
    /// About one cloud's width, metres.
    pub size_m: f32,
    /// How much small noise frays the edges, 0..1.
    pub detail: f32,
    /// Steps along a view ray (16 to 64).
    pub steps: u32,
    /// Wind at the cloud bases, metres per second along +x (east) and +z
    /// (south). Their shadows sweep over the land at the same speed.
    #[serde(default)]
    pub wind_mps: Option<[f32; 2]>,
}

/// Engine's `Atmosphere`, as data: Earth's air with more dust and water.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Air {
    /// Dust and water in the air: 1 very clear, 5 to 15 a summer haze.
    pub haze: f32,
    /// How high the haze reaches (m; Earth's clear air 1200).
    #[serde(default)]
    pub haze_height_m: Option<f32>,
    /// How many times thicker the air between eye and scene is drawn, so
    /// a few kilometres of land read as far as tens.
    pub distance_scale: f32,
    /// Light the ground throws back up (sRGB 0..255).
    #[serde(default)]
    pub ground: Option<[u8; 3]>,
}

impl Air {
    /// The air of several regions mixed by weight (weights need not add
    /// to 1). Haze mixes in log space, so a clear and a dusty region meet
    /// half way to the eye, not with the dust winning.
    pub fn mix<'a>(parts: impl IntoIterator<Item = (&'a Air, f32)>) -> Option<Air> {
        let (mut w, mut haze, mut top, mut scale, mut ground) =
            (0.0f32, 0.0f32, 0.0f32, 0.0f32, [0.0f32; 3]);
        let mut any_ground = None;
        for (a, k) in parts {
            if k <= 0.0 {
                continue;
            }
            w += k;
            haze += k * a.haze.max(0.01).ln();
            top += k * a.haze_height_m.unwrap_or(1200.0);
            scale += k * a.distance_scale;
            let g = a.ground.unwrap_or([90, 90, 80]);
            any_ground = any_ground.or(a.ground);
            for i in 0..3 {
                ground[i] += k * g[i] as f32;
            }
        }
        (w > 0.0).then(|| Air {
            haze: (haze / w).exp(),
            haze_height_m: Some(top / w),
            distance_scale: scale / w,
            ground: any_ground.map(|_| ground.map(|g| (g / w).round().clamp(0.0, 255.0) as u8)),
        })
    }

    /// How far apart two airs are, for deciding when to tell Engine (a new
    /// atmosphere costs a recompute): the largest relative step of any part.
    pub fn change(&self, other: &Air) -> f32 {
        let rel = |a: f32, b: f32| (a - b).abs() / a.abs().max(b.abs()).max(1e-3);
        let g = match (self.ground, other.ground) {
            (Some(a), Some(b)) => (0..3)
                .map(|i| (a[i] as f32 - b[i] as f32).abs() / 255.0)
                .fold(0.0, f32::max),
            (None, None) => 0.0,
            _ => 1.0,
        };
        rel(self.haze, other.haze)
            .max(rel(
                self.haze_height_m.unwrap_or(1200.0),
                other.haze_height_m.unwrap_or(1200.0),
            ))
            .max(rel(self.distance_scale, other.distance_scale))
            .max(g)
    }
}

/// The air that follows the camera over region borders: eases towards the
/// air of where it is, and says when the change is worth a new atmosphere.
#[derive(Debug, Clone)]
pub struct AirFollow {
    shown: Air,
    now: Air,
    /// `now`'s ground light unrounded, so slow easing still moves it.
    ground: [f32; 3],
    since: f32,
}

impl AirFollow {
    /// The air Engine was last given.
    pub fn shown(&self) -> &Air {
        &self.shown
    }

    pub fn new(start: Air) -> Self {
        let ground = start.ground.unwrap_or([90, 90, 80]).map(f32::from);
        AirFollow {
            shown: start.clone(),
            now: start,
            ground,
            since: 0.0,
        }
    }

    /// One step towards `want` (`dt` seconds); `Some` when Engine should
    /// get a new atmosphere (at most about once a second, and only for a
    /// change one would see).
    pub fn step(&mut self, want: &Air, dt: f32) -> Option<&Air> {
        let k = 1.0 - (-dt / 6.0).exp();
        self.now = Air::mix([(&self.now, 1.0 - k), (want, k)]).unwrap_or_else(|| want.clone());
        if let Some(g) = want.ground {
            for i in 0..3 {
                self.ground[i] += (g[i] as f32 - self.ground[i]) * k;
            }
            self.now.ground = Some(self.ground.map(|v| v.round() as u8));
        }
        // Close enough: take the air as it is wanted. The easing alone never
        // gets there (haze mixes through ln/exp, the ground rounds), and a
        // last tiny step each second would cost Engine a new sky each time.
        if self.now.change(want) < 0.01 {
            self.now = want.clone();
            if let Some(g) = want.ground {
                self.ground = g.map(f32::from);
            }
        }
        self.since += dt;
        let far = self.now.change(&self.shown);
        if (far > 0.04 || (far > 0.0 && self.now == *want)) && self.since > 1.0 {
            self.shown = self.now.clone();
            self.since = 0.0;
            return Some(&self.shown);
        }
        None
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clouds {
    /// Share of the sky covered, 0..1.
    pub cover: f32,
    /// How opaque, 0..1.
    pub density: f32,
}

/// Engine's `ColorGrade`, as data.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grade {
    pub exposure: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub temperature: f32,
    pub shadows: [f32; 3],
    pub highlights: [f32; 3],
    pub vignette: f32,
    /// Engine's colour mixer: per colour range (red, gold, yellow-green,
    /// green, cyan, blue) a strength and a hue shift in degrees. Left out:
    /// none. Fades out by night.
    #[serde(default)]
    pub colors: Option<ColorMixData>,
    /// What changes at full night (blended in as the sun goes down).
    #[serde(default)]
    pub night: Option<NightGrade>,
}

/// Engine's `ColorMix`, as data.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColorMixData {
    pub saturation: [f32; 6],
    #[serde(default)]
    pub hue_deg: [f32; 6],
}

impl Grade {
    /// The colour mixer for Engine (neutral when the data has none).
    pub fn color_mix(&self) -> engine::grading::ColorMix {
        self.colors
            .as_ref()
            .map_or(engine::grading::ColorMix::NEUTRAL, |c| {
                engine::grading::ColorMix {
                    saturation: c.saturation,
                    hue_deg: c.hue_deg,
                }
            })
    }
}

/// The grade's night: added to the day grade at full night.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NightGrade {
    /// Stops added (negative: darker).
    #[serde(default)]
    pub exposure: f32,
    /// Times the day's saturation.
    #[serde(default = "one")]
    pub saturation: f32,
    /// Added to the temperature (negative: cooler).
    #[serde(default)]
    pub temperature: f32,
    /// Added to the contrast.
    #[serde(default)]
    pub contrast: f32,
    /// Times the day's dark and bright tones (moonlight's blue).
    #[serde(default = "white")]
    pub shadows: [f32; 3],
    #[serde(default = "white")]
    pub highlights: [f32; 3],
    /// How far the eye may open up in the dark at full night, in stops
    /// (Engine's default 3); less keeps the night dark.
    #[serde(default)]
    pub eye_brighter_stops: Option<f32>,
}

fn white() -> [f32; 3] {
    [1.0; 3]
}

impl Grade {
    /// This grade with `night` (0 day .. 1 full night) of its night in it.
    /// How far the eye may open up in the dark, in stops, at `night`.
    pub fn eye_brighter_at_night(&self, night: f32) -> f32 {
        let full = self
            .night
            .as_ref()
            .and_then(|n| n.eye_brighter_stops)
            .unwrap_or(3.0);
        3.0 + (full - 3.0) * night.clamp(0.0, 1.0)
    }

    /// This grade turned by a region's shift.
    pub fn shifted(&self, s: &GradeShift) -> Grade {
        let mut g = self.clone();
        g.exposure += s.exposure;
        g.temperature += s.temperature;
        g.saturation *= s.saturation;
        g.contrast *= s.contrast;
        for i in 0..3 {
            g.shadows[i] *= s.shadows[i];
            g.highlights[i] *= s.highlights[i];
        }
        g
    }

    pub fn at_night(&self, night: f32) -> Grade {
        let mut g = self.clone();
        if let Some(n) = &self.night {
            let t = night.clamp(0.0, 1.0);
            g.exposure += n.exposure * t;
            g.saturation *= 1.0 + (n.saturation - 1.0) * t;
            g.temperature += n.temperature * t;
            g.contrast += n.contrast * t;
            // The colour mixer is a daylight look: it fades out by night.
            if let Some(c) = g.colors.as_mut() {
                for i in 0..6 {
                    c.saturation[i] = 1.0 + (c.saturation[i] - 1.0) * (1.0 - t);
                    c.hue_deg[i] *= 1.0 - t;
                }
            }
            for i in 0..3 {
                g.shadows[i] *= 1.0 + (n.shadows[i] - 1.0) * t;
                g.highlights[i] *= 1.0 + (n.highlights[i] - 1.0) * t;
            }
        }
        g
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ao {
    pub radius_m: f32,
    pub intensity: f32,
}

impl LightFile {
    pub fn load(path: &Path) -> Result<Self, String> {
        solvane_base::files::read_json(path)
    }

    /// The light of a region (by biome id).
    pub fn region(&self, id: &str) -> Result<&RegionLight, String> {
        self.regions
            .get(id)
            .ok_or_else(|| format!("data/looks/light.json has no region {id:?}"))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_light_file_loads_and_names_every_biome_we_draw() {
        let dir = solvane_base::repo::data();
        let f = super::LightFile::load(&dir.join("looks/light.json")).unwrap();
        let r = f.region("suncoast_downs").unwrap();
        assert!((0.0..24.0).contains(&r.hour) && (0.0..=1.0).contains(&r.air));
        let map = solvane_areas::world::WorldMap::load(&dir, "veridia").unwrap();
        let pockets_json = std::fs::read_to_string(dir.join("world/veridia/pockets.json")).unwrap();
        let pockets: solvane_areas::pockets::PocketsFile =
            serde_json::from_str(&pockets_json).unwrap();
        for id in f
            .air
            .keys()
            .chain(f.grade_shift.keys())
            .chain(f.mist.keys())
            .chain(f.snow.keys())
        {
            assert!(
                map.regions.iter().any(|g| &g.biome == id),
                "light.json air, grade_shift, mist or snow names no region: {id}"
            );
        }
        for id in f.water.keys() {
            assert!(
                id == super::WaterTint::FRESH
                    || id == solvane_areas::continent::coral::REEF_WATER
                    || id == solvane_areas::continent::kelp::KELP_WATER
                    || id == solvane_areas::continent::lagoon::LAGOON_WATER
                    || id == solvane_areas::continent::arch::ARCH_WATER
                    || id == solvane_areas::continent::valley::VALLEY_WATER
                    || id == solvane_areas::continent::valley::NIGHT_WATER
                    || id == solvane_areas::continent::valley::SHIP_WATER
                    || map.regions.iter().any(|g| &g.biome == id)
                    || pockets.pockets.iter().any(|p| &p.id == id)
                    || solvane_base::repo::data().join(format!("dungeons/{id}.json")).is_file(),
                "light.json water names no region, reef, forest, lagoon, arch, valley, pocket or dungeon: {id}"
            );
        }
    }

    #[test]
    fn air_mixes_across_a_border_and_settles() {
        use super::{Air, AirFollow};
        let clear = Air {
            haze: 4.0,
            haze_height_m: Some(1000.0),
            distance_scale: 10.0,
            ground: Some([100, 100, 100]),
        };
        let dusty = Air {
            haze: 25.0,
            haze_height_m: Some(2000.0),
            distance_scale: 14.0,
            ground: Some([200, 100, 60]),
        };
        let half = Air::mix([(&clear, 1.0), (&dusty, 1.0)]).unwrap();
        assert!(
            (half.haze - 10.0).abs() < 0.1,
            "haze meets half way in log space: {}",
            half.haze
        );
        assert_eq!(half.ground, Some([150, 100, 80]));
        let mut f = AirFollow::new(clear.clone());
        let mut sent = 0;
        for _ in 0..60 * 40 {
            sent += f.step(&dusty, 1.0 / 60.0).is_some() as u32;
        }
        assert!(
            sent >= 3 && sent <= 40,
            "a few new atmospheres on the way, not one a frame: {sent}"
        );
        let last = f.step(&dusty, 1.0 / 60.0);
        assert!(last.is_none());
        assert_eq!(f.shown(), &dusty, "settles on the air wanted");
        // Settled: no new atmosphere while standing in the same air (each
        // one costs Engine a new sky; it used to come once a second).
        let mut again = 0;
        for _ in 0..60 * 60 {
            again += f.step(&dusty, 1.0 / 60.0).is_some() as u32;
        }
        assert_eq!(again, 0, "settled air sends nothing more");
        // At a border: the mix of two regions settles just the same.
        let mut f = AirFollow::new(clear.clone());
        let mut late = 0;
        for i in 0..60 * 60 {
            let sent = f.step(&half, 1.0 / 60.0).is_some();
            late += (sent && i > 60 * 30) as u32;
        }
        assert_eq!(late, 0, "nothing more once settled at a border");
    }
}
