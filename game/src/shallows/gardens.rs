//! The approach from the beach, and the banks that frame the wreck.
//! Each patch has a tall back, a broken lip and an apron of moving grass.
use super::{kelp, reef, skin, Batch, Continent, EngineResult, Mesh, Place, Rng, Site, Touch};
use solvane_base::flat;

#[derive(Clone, Copy)]
enum Growth {
    Fan,
    Scroll,
    Ribbon,
    Grass,
}

use self::Growth::*;

pub(super) fn wreck() -> Option<[f32; 2]> {
    solvane_rules::quests::dives::finds()
        .iter()
        .find(|f| f.id == "coast/wreck")
        .map(|f| f.at)
}

/// The same screens can serve several patches, including the much deeper
/// water around the Free Rent.
pub(super) struct Gardens {
    pub rock: Vec<Batch>,
    pub grass: Vec<Batch>,
    rng: Rng,
}

impl Gardens {
    pub fn plant(c: &Continent, site: Site) -> EngineResult<Self> {
        let make = |mesh: Mesh, touch| Batch::new(mesh, touch, vec![]);
        // Scroll corals are stone, and as wide as a swimmer is tall.
        let stone = Touch::Firm(0.25);
        let mut out = Self {
            rock: vec![],
            grass: vec![],
            rng: Rng::new(1931),
        };
        for seed in 1..=3 {
            out.rock.push(make(skin::coral(reef::outcrop(seed)?)?, stone));
            out.rock.push(make(skin::coral(reef::plates(seed)?)?, stone));
            out.rock.push(make(skin::blades(kelp::model(seed)?, 2.9, 0.42)?, Touch::Soft));
            out.grass.push(make(skin::blades(reef::grass(seed)?, 0.45, 0.09)?, Touch::Soft));
        }
        let p = site.bed;
        for side in [-1., 1.] {
            // Stagger the two lips. The lane points to the open book, with
            // gaps on both sides for an easy turn out towards the anchor.
            for dx in [-17., -10., -4., 1., 7., 13.] {
                let x = p.x + dx + 1.2 * side + out.rng.range([-1., 1.]);
                let z = p.z + side * out.rng.range([4.3, 5.65]);
                out.patch(c, site, x, z, side);
            }
        }
        // The hull is open at both ends. Leave the gap between the wreck
        // and the dome clear and grow kelp beyond them, against the sky.
        if let Some([x, z]) = wreck() {
            for (dx, dz, side) in [
                (-8., -6.5, -1.),
                (-3., -5., -1.),
                (5., -2., -1.),
                (-11., 6., 1.),
                (-4., 5., 1.),
                (4.5, 5., 1.),
            ] {
                out.patch(c, site, x + dx, z + dz, side);
            }
        }
        Ok(out)
    }

    fn patch(&mut self, c: &Continent, site: Site, x: f32, z: f32, side: f32) {
        let mut shoot = |kind, dx: f32, dz: f32, scale: f32| {
            let (height, radius) = match kind {
                Fan => (0.9, 0.85),
                Scroll => (1.15, 1.16),
                Ribbon => (3., 1.17),
                Grass => (0.52, 0.45),
            };
            let x = x + dx + self.rng.range([-0.26, 0.26]);
            let z = z + dz * side + self.rng.range([-0.26, 0.26]);
            let y = c.height(x, z);
            let scale = (scale * self.rng.range([0.8, 1.2])).min((site.sea - y - 0.45) / height);
            let spread = radius * scale;
            if scale < 0.42
                || (z - site.bed.z).abs() < 2. + spread
                || solvane_rules::quests::dives::finds().iter().any(|f| {
                    f.wet
                        && flat::dist(f.at, [x, z])
                            < spread
                                + match f.kind.as_str() {
                                    "dome" => 3.45,
                                    _ => 1.45,
                                }
                })
            {
                return;
            }
            let variant = self.rng.count([0, 2]) as usize;
            let (batch, angle) = match kind {
                Fan => (&mut self.rock[variant * 3], 180.),
                Scroll => (&mut self.rock[variant * 3 + 1], 180.),
                Ribbon => (&mut self.rock[variant * 3 + 2], 32.),
                Grass => (&mut self.grass[variant], 30.),
            };
            batch.places.push(
                Place::new(x, y, z)
                    .with_yaw_deg(self.rng.range([-angle, angle]))
                    .with_scale(scale),
            );
        };
        shoot(Scroll, 0., 0., 1.4);
        shoot(Fan, -1.37, -0.25, 1.26);
        shoot(Fan, 1.28, 0.32, 1.53);
        shoot(Scroll, 1.64, -0.57, 0.74);
        shoot(Fan, -0.38, -1.02, 0.74);
        shoot(Ribbon, -0.84, 1.37, 1.06);
        shoot(Ribbon, 0.17, 1.83, 0.82);
        for i in -3..=3 {
            let dx = i as f32 * 0.69;
            let fringe = -1.56 + dx.abs() * 0.4;
            shoot(Grass, dx, fringe, 1.24);
            shoot(Grass, dx - 0.25, fringe - 0.27, 0.85);
            shoot(Grass, dx + 0.16, fringe + 0.31, 1.5);
        }
    }
}
