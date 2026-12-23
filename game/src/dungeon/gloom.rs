//! The faint light and the mist a dungeon holds where none of its fires
//! reach: enough for the shape of a hall and its far wall to be guessed.
use super::*;
use engine::lamps::UnderLandLight;

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Gloom {
    /// The light from everywhere at once (sRGB) and its strength.
    fill: [u8; 3],
    strength: f32,
    /// What far walls fade into (sRGB), and how bright that is.
    mist: [u8; 3],
    mist_strength: f32,
    /// How much of the view a metre takes away.
    mist_per_m: f32,
}

impl Gloom {
    pub fn light(&self) -> UnderLandLight {
        let color = |[r, g, b]: [u8; 3]| rgb(r, g, b);
        UnderLandLight {
            fill: color(self.fill),
            strength: self.strength,
            mist: color(self.mist),
            mist_strength: self.mist_strength,
            mist_per_m: self.mist_per_m,
        }
    }
}
