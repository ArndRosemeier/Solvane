//! What a volcano breathes out: the great plume that leans with the wind,
//! steam where lava meets the sea, and small vents on the cone.
use engine::fx_volumes::{FxVolume, FxVolumeId};
use engine::prelude::*;
use solvane_areas::continent::volcano::Volcano;
use solvane_base::ease::smoothstep;
use solvane_base::flat;

/// The way the plume drifts, a heading.
pub(super) const WIND_DEG: f32 = 62.0;
/// Its pieces, from the crater to where it thins out in the sky.
const PIECES: usize = 6;
/// Where the plume's middle is after `t` of its length (metres out, up),
/// and how wide it is there.
const LONG_M: f32 = 760.0;
const HIGH_M: f32 = 430.0;

fn middle(t: f32) -> (f32, f32, f32) {
    // It shoots up at first; the wind takes it as it slows.
    let out = LONG_M * t.powf(1.55);
    let up = HIGH_M * (1.0 - (1.0 - t).powf(2.1));
    (out, up, 26.0 + 118.0 * t.powf(0.85))
}

/// The plume's middle after `t` of its length, and how wide it is there.
pub(super) fn at(v: &Volcano, t: f32) -> (Vec3, f32) {
    let from = Vec3::new(v.spec.at[0], v.spec.lake.y_m + 4.0, v.spec.at[1]);
    let [dx, dz] = flat::toward(WIND_DEG);
    let (out, up, r) = middle(t);
    (from + Vec3::new(dx * out, up, dz * out), r)
}

pub struct Plume {
    pieces: Vec<FxVolumeId>,
    others: Vec<FxVolumeId>,
}

impl Plume {
    pub fn new(world: &mut World, v: &Volcano) -> EngineResult<Self> {
        let mut others = vec![];
        for f in v.flows.iter().filter(|f| f.sea) {
            let Some(end) = f.points.last() else { continue };
            let at = Vec3::new(end.at[0], end.y, end.at[1]);
            for (k, (r, up, thick)) in [(11.0, 5.0, 0.55), (21.0, 30.0, 0.3)]
                .into_iter()
                .enumerate()
            {
                let steam = FxVolume::smoke(at + Vec3::Y * up, r, rgb(226, 228, 232))
                    .capsule(wind(0.9), r * 2.6)
                    .taper(0.45)
                    .density(thick)
                    .flow(wind(1.3) * 4.0)
                    .erosion(0.8)
                    .seed(40 + k as u32);
                others.push(world.fx_volumes_mut().spawn(steam)?);
            }
        }
        // Vents high on the cone, on the lee side of the flows.
        let [cx, cz] = v.spec.at;
        for (k, bearing) in [62.0, 151.0, 238.0, 297.0].into_iter().enumerate() {
            let r = v.spec.rim_m * (1.12 + 0.5 * k as f32);
            let [x, _, z] = flat::ahead([cx, 0.0, cz], bearing, r);
            let y = v.raise(v.spec.foot_y_m, x, z);
            let vent = FxVolume::smoke(Vec3::new(x, y + 13.0, z), 9.0, rgb(206, 203, 196))
                .capsule(wind(1.1), 30.0)
                .taper(0.12)
                .density(0.2)
                .flow(wind(1.4) * 2.2)
                .erosion(0.85)
                .seed(60 + k as u32);
            others.push(world.fx_volumes_mut().spawn(vent)?);
        }
        Ok(Self {
            pieces: vec![],
            others,
        })
    }

    /// `fury`: how hard it erupts just now, 0 to 1.
    pub fn update(&mut self, world: &mut World, v: &Volcano, fury: f32) -> EngineResult<()> {
        for k in 0..PIECES {
            let [a, b] = [k, k + 1].map(|k| k as f32 / PIECES as f32);
            let ((low, ra), (high, rb)) = (at(v, a), at(v, b));
            let way = high - low;
            // Darker ash while it erupts; paler where it thins.
            let pale = rgb(150, 141, 132).lerp(rgb(196, 190, 184), a);
            let color = pale.lerp(rgb(66, 58, 55), fury * (1.0 - 0.5 * a));
            let r = rb * (1.0 + 0.35 * fury);
            let piece = FxVolume::smoke((low + high) * 0.5, r, color)
                .capsule(way, way.length() * 0.92)
                .taper(ra / rb)
                .density((0.62 - 0.44 * smoothstep(0.1, 1.0, a)) * (1.0 + 0.8 * fury))
                .flow(way.normalize_or(Vec3::Y) * (15.0 - 7.0 * a))
                .turbulence(0.75)
                .erosion(0.62 + 0.2 * a)
                .opacity(1.0 - 0.45 * smoothstep(0.55, 1.0, b))
                .seed(20 + k as u32);
            match self.pieces.get(k) {
                Some(&id) => world.fx_volumes_mut().set(id, piece)?,
                None => self.pieces.push(world.fx_volumes_mut().spawn(piece)?),
            }
        }
        Ok(())
    }

    pub fn end(self, world: &mut World) {
        for id in self.pieces.into_iter().chain(self.others) {
            world.fx_volumes_mut().remove(id);
        }
    }
}

/// Up, leaning with the wind; the more `up`, the steeper.
fn wind(up: f32) -> Vec3 {
    let [x, z] = flat::toward(WIND_DEG);
    Vec3::new(x, up, z).normalize()
}
