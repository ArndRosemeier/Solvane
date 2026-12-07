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
#[derive(Debug, Clone, Deserialize)]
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
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ao {
    pub radius_m: f32,
    pub intensity: f32,
}

impl LightFile {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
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
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
        let f = super::LightFile::load(&dir.join("looks/light.json")).unwrap();
        let r = f.region("suncoast_downs").unwrap();
        assert!((0.0..24.0).contains(&r.hour) && (0.0..=1.0).contains(&r.air));
    }
}
