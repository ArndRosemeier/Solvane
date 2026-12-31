//! The faint light and the mist a dungeon holds where none of its fires
//! reach: enough for the shape of a hall and its far wall to be guessed.
use super::*;
use engine::lamps::UnderLandLight;
use engine::rng::name_hash;
use solvane_areas::dungeon::PieceKind;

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

/// Mist that lies in one room: what comes through it shows its light before
/// its body.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Mist {
    /// The chamber it fills from wall to wall.
    #[serde(rename = "in")]
    room: String,
    /// How high it stands over the floor, m.
    high_m: f32,
    /// So far one sees into it, m.
    see_m: f32,
}

impl Mist {
    pub(super) fn lie(&self, warren: &Warren) -> EngineResult<embers::Embers> {
        let piece = warren.file().pieces.iter().find(|p| p.id == self.room);
        let Some(PieceKind::Chamber { at, size, yaw_deg, .. }) = piece.map(|p| &p.kind) else {
            return Err(EngineError::InvalidValue(format!("{}: mist lies in {:?}, which is no chamber", warren.id(), self.room)));
        };
        let middle = Vec3::from_array(*at) + Vec3::Y * (self.high_m * 0.5 - 0.3);
        let bank = LocalFog::ground_mist(middle, Vec3::new(size[0] * 2., self.high_m, size[2] * 2.))
            .yaw(*yaw_deg)
            .visibility(self.see_m)
            .falloff(self.high_m * 0.7)
            .patchiness(0.55)
            .patch_size(6.)
            .wind(Vec3::new(0.22, 0., 0.12))
            .edge(1.5)
            .seed(name_hash(0, &self.room) as u32);
        Ok(embers::Embers::mist(middle, size[0].max(size[2]) + 40., bank))
    }
}

/// What rises from its lava, and the mist in its rooms.
pub(super) fn with_mists(mut rising: Vec<embers::Embers>, mists: &[Mist], warren: &Warren) -> EngineResult<Vec<embers::Embers>> {
    for m in mists {
        rising.push(m.lie(warren)?);
    }
    Ok(rising)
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
