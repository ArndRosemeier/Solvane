//! Ember Terraces, from calibration/concord_span/concept/landfall.png.
//! Leave the crossing at the red steps. Go under the dragons or take
//! the east fork between the springs. Both roads lead to the market.
use super::{bazaar, beam, cinderwick, Art};
use crate::land::{add_box, quad};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use std::f32::consts::TAU;

pub(super) mod dial;
mod garden;
mod lights;
mod relief;

fn pin(land: &Continent, id: &str) -> Option<Vec3> {
    let [x, z] = land.map.places.iter().find(|p| p.id == id)?.at;
    Some(v(x, land.height(x, z), z))
}

// Both pilot instruments sight the actual lights. The drowned roof is
// dimensioned from the waterline, the high fire from its foundation.
pub(super) fn beacon(land: &Continent) -> Option<Vec3> {
    Some(pin(land, "terrace_beacon")? + Vec3::Y * 32.)
}

pub(super) fn temple(land: &Continent) -> Option<Vec3> {
    Some(pin(land, "drowned_temple")?.with_y(land.map.frame.sea_level_m + 5.))
}

pub(in crate::towns) fn build(land: &Continent, art: &mut Art) -> EngineResult<()> {
    let (Some(foot), Some(court), Some(high), Some(low)) = (
        pin(land, "solkara_landing"),
        pin(land, "sun_terrace"),
        beacon(land),
        temple(land),
    ) else {
        return Err(EngineError::InvalidValue(
            "Solkara needs the Concord landing, Sun-Terrace and both navigation lights".into(),
        ));
    };
    art.outpost(|art| {
        let mut s = Site::new(land, art, foot);
        processional(&mut s, court.z - foot.z)?;
        garden::baths(&mut s)?;
        lights::high(&mut s, high - foot)?;
        s.publish()
    })?;
    for run in land.lava_runs() {
        art.outpost(|art| super::lava_run::raise(run, art, &|x, z| land.drawn_height(x, z)))?;
    }
    art.outpost(|art| {
        let mut s = Site::new(land, art, court);
        lights::practice(&mut s)?;
        s.publish()?;
        dial::build(land, art)
    })?;
    art.outpost(|art| {
        let mut s = Site::new(land, art, low);
        lights::drowned(&mut s)?;
        s.publish()
    })
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn gold() -> Color {
    rgb(237, 167, 66)
}

fn oxblood() -> Color {
    rgb(159, 58, 38)
}

fn block(m: &mut Mesh, base: Vec3, size: Vec3, dye: Color) -> EngineResult<()> {
    add_box(m, &Mat4::from_translation(base), size, dye)
}

fn drum(m: &mut Mesh, at: Vec3, axis: Vec3, r: f32, length: f32, dye: Color) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&[at - axis * length * 0.5, at + axis * length * 0.5], r);
    m.append_translated(&Mesh::cylinder(at, axis, r, length, 20, dye)?, Vec3::ZERO)
}

// Local +Z points into town. Mutate only via build on the town worker.
struct Site<'a> {
    land: &'a Continent,
    art: &'a mut Art,
    at: Place,
    basalt: Mesh,
    red: Mesh,
    bronze: Mesh,
    lit: Mesh,
    leaves: Mesh,
}

impl<'a> Site<'a> {
    fn new(land: &'a Continent, art: &'a mut Art, p: Vec3) -> Self {
        Self {
            land,
            art,
            at: Place::new(p.x, p.y, p.z),
            basalt: Mesh::new(),
            red: Mesh::new(),
            bronze: Mesh::new(),
            lit: Mesh::new(),
            leaves: Mesh::new(),
        }
    }

    fn ground(&self, x: f32, z: f32) -> Vec3 {
        let o = self.at.position;
        v(x, self.land.height(x + o.x, z + o.z) - o.y, z)
    }

    fn solid(&mut self, base: Vec3, size: Vec3) {
        let p = self.at.position + base + Vec3::Y * size.y * 0.5;
        self.art.solid(Place::new(p.x, p.y, p.z), size * 0.5);
    }

    fn masonry(&mut self, base: Vec3, size: Vec3, dye: Color) -> EngineResult<()> {
        self.solid(base, size);
        block(&mut self.red, base, size, dye)
    }

    fn publish_leaves(&mut self) {
        if self.leaves.face_count() > 0 {
            let mut leaves = std::mem::take(&mut self.leaves);
            leaves.set_surface_material(SurfaceMaterial::DEFAULT.with_variation(55., 2.8));
            self.art.add(leaves, self.at);
        }
    }

    fn publish(mut self) -> EngineResult<()> {
        self.publish_leaves();
        for (mut mesh, rock, pitch, moss) in [
            (self.basalt, NaturalLayer::Basalt, 2.2, 0.29),
            (self.red, NaturalLayer::Limestone, 1.24, 0.055),
        ] {
            if mesh.face_count() > 0 {
                mesh.set_surface_material(SurfaceMaterial::STONE.with_variation(48., 5.));
                texture_layer(rock).apply_scaled(&mut mesh, pitch)?;
                mesh.set_growth(Growth {
                    moss,
                    lichen: 0.064,
                    stains: 0.58,
                })?;
                self.art.add(mesh, self.at);
            }
        }
        bazaar::metal(&mut self.bronze);
        self.lit.set_surface_material(SurfaceMaterial {
            emission: 5.6,
            ..SurfaceMaterial::DEFAULT
        });
        self.bronze.append_translated(&self.lit, Vec3::ZERO)?;
        self.art.add(self.bronze, self.at);
        Ok(())
    }
}

// Short, very deep treads over the road. Bound every riser against the
// *lower* edge so a steep road can never leave a wall across the route.
fn tread(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.047).min(a.min(b) + 0.21)
}

// Sample the full stone footprint on the town worker. The branch into the
// baths changes the crossfall even when the middle of the road stays flat.
fn step_top(start: f32, end: f32, ground: impl Fn(f32, f32) -> f32) -> f32 {
    let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
    for column in -12..=12 {
        for z in [start, (start + end) * 0.5, end] {
            let y = ground(column as f32 * 0.5, z);
            low = low.min(y);
            high = high.max(y);
        }
    }
    tread(low, high)
}

const FIRST: f32 = 2.;
const COURT_GAP: f32 = 26.;
pub(crate) fn step_bounds(land: &Continent) -> Option<(Vec2, Vec2)> {
    let spot = |id: &str| {
        land.map
            .places
            .iter()
            .find(|p| p.id == id)
            .map(|p| Vec2::from_array(p.at))
    };
    let foot = spot("solkara_landing")?;
    let court = spot("sun_terrace")?;
    Some((
        foot + Vec2::new(-6., FIRST),
        Vec2::new(foot.x + 6., court.y - COURT_GAP),
    ))
}

fn processional(s: &mut Site<'_>, length: f32) -> EngineResult<()> {
    let stop = length - COURT_GAP;
    let mut start = FIRST;
    let mut row = 0;
    while start + 0.02 < stop {
        let end = (start + 1.18_f32).min(stop);
        let y = step_top(start, end, |x, z| s.ground(x, z).y);
        let centre = v(0., y, (start + end) * 0.5);
        // A single unbroken collision surface under the staggered joints.
        s.solid(centre - Vec3::Y * 0.39, v(12., 0.39, end - start));
        let mut left = -6.;
        for j in 0..6 {
            let right = if j == 5 {
                6.
            } else {
                -4. + 2. * j as f32 + 0.61 * ((row % 2) as f32 - 0.5)
            };
            let dye = rgb(188, 80, 52).lerp(rgb(239, 157, 97), ((row + j * 3) % 7) as f32 * 0.088);
            let block_at = centre + v((left + right) * 0.5, -0.39, 0.);
            block(
                &mut s.red,
                block_at,
                v(right - left - 0.014, 0.39, end - start - 0.009),
                dye,
            )?;
            left = right;
        }
        if row % 4 == 0 && start + 4.72 < stop {
            for sign in [-1., 1.] {
                // Both the east fork and turning bays open all the way
                // to the verge. The returning player sees the same suns.
                let z = start + 2.36;
                if !(52. ..=82.).contains(&z) && row % 20 != 16 {
                    let p = s.ground(sign * 6.35, z);
                    let h = if row % 20 == 0 { 1.28 } else { 0.74 };
                    s.masonry(p - Vec3::Y * 1.4, v(0.82, 1.4 + h, 4.69), oxblood())?;
                    block(
                        &mut s.red,
                        p + Vec3::Y * h,
                        v(0.99, 0.16, 4.71),
                        rgb(243, 163, 106),
                    )?;
                    if h > 1. {
                        lights::lantern(s, p + Vec3::Y * (h + 0.16))?;
                    }
                }
            }
        }
        row += 1;
        start = end;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_base::flat;

    #[test]
    fn deep_treads_never_build_a_wall_on_the_lower_approach() {
        let fork = |x: f32, z: f32| 12. - (0.85 - (x - 3.).abs()).max(0.) + z * 0.08;
        let y = step_top(0., 1., fork);
        assert!(y > fork(3., 0.) && y - fork(3., 0.) < 0.22);
        for dz in [-0.46, -0.16, 0., 0.08, 0.22, 0.46] {
            let low = 12_f32.min(12. + dz);
            let y = tread(12., 12. + dz);
            assert!(y > low && y - low < 0.22);
            assert_eq!(y, tread(12. + dz, 12.));
        }
    }

    #[test]
    #[ignore = "slow: build Veridia and the actual Solkara terraces"]
    fn ember_both_processions_and_the_practice_mark_stay_open() {
        let data = solvane_base::repo::data();
        let land =
            crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap();
        let mut art = Art::default();
        build(&land, &mut art).unwrap();
        assert_eq!(art.springs.len(), 1);
        let (veil, _, spray, pools) = &art.springs[0];
        assert!(veil.is_none() && spray.is_empty());
        assert_eq!(pools.len(), 6);
        assert_eq!(art.falls.len(), 4);
        assert!(art.steam.len() >= 3);
        assert_eq!(art.outposts.len(), 3 + land.lava_runs().len());
        let cover = crate::space::TownCover::new(art.cover().collect());
        let clear = |x: f32, z: f32| {
            let p = v(x, land.height(x, z), z);
            assert!(
                !cover.blocks(p + Vec3::Y * 0.30, p + Vec3::Y * 2.3),
                "blocked at {p:?}"
            );
        };
        let landing = pin(&land, "solkara_landing").unwrap();
        let court = pin(&land, "sun_terrace").unwrap();
        for i in 0..=180 {
            for dx in [-3., 0., 3.] {
                clear(landing.x + dx, landing.z + i as f32);
            }
        }
        for road in &land.roads {
            for pair in road.line.windows(2) {
                let [x, z] = pair[0];
                let dx = pair[1][0] - x;
                let dz = pair[1][1] - z;
                let n = dx.hypot(dz).ceil().max(1.) as usize;
                for j in 0..n {
                    let t = j as f32 / n as f32;
                    let (x, z) = (x + dx * t, z + dz * t);
                    if flat::dist([x, z], landing) < 225. {
                        clear(x, z);
                    }
                }
            }
        }
        for dx in -11..=0 {
            clear(court.x + dx as f32, court.z);
        }
    }
}
