//! The vault and its optional hydraulic chapel share a datum at the dry vigil.
use super::*;
use crate::dungeon::sluice;
use solvane_rules::inventory::{Goods, Thing};

pub(super) const AT: Vec3 = Vec3::new(crypt::ENTRY_X, crypt::DEPTH, crypt::CELL);
pub(super) const KEY: &str = "duskhollow_keep/signet";
pub(super) const SIGNET: Vec3 = Vec3::new(-4., 0., -20.);
pub(super) const DOOR: access::Portal = access::Portal {
    id: "duskhollow_keep/vault",
    at: Vec3::new(0., 0., -26.),
    width: 4.,
    height: 4.,
    lever: None,
};
pub(super) const CACHE: &str = "duskhollow_keep/memory";
pub(super) const SHRINE: Vec3 = Vec3::new(29., 0., -13.);
pub(super) const RELEASE: &str = "duskhollow_keep/spillway";
const HANDLE: Vec3 = Vec3::new(11.6, 0., -13.);
const WATER: Vec3 = Vec3::new(13., -2.75, -13.);

pub(super) fn install(host: &mut Host, at: Vec3) -> Result<(), String> {
    let here = |p: Vec3| (at + AT + p).to_array();
    let name = "House Vane signet";
    host.install_mechanism(Mechanism::key_source(
        KEY,
        here(SIGNET),
        "Take House Vane signet",
        name,
    ))?;
    host.install_mechanism(
        Mechanism::progress_door(
            DOOR.id,
            here(DOOR.at),
            0.,
            DOOR.width,
            DOOR.height,
            KEY,
            name,
        )
        // From the baron's side the seal lifts by hand: nobody put inside the
        // vault (the Gate, a save from another world) is shut in with him.
        .opens_from_behind(),
    )?;
    host.install_sluice(
        (RELEASE, here(HANDLE)),
        (CACHE, here(SHRINE)),
        Thing::Goods(Goods {
            id: "vane_baptism_roll".into(),
            name: "Lead scroll of the drowned names".into(),
            kind: "relic".into(),
            value: 325,
            weight: 0.65,
        }),
        false,
    )
}

// Bounds of the walkable slabs, shared by collision, camp placement and restore.
const SLABS: [[f32; 4]; 6] = [
    [-8.35, 8.35, -47.5, -3.],
    [-2.5, 2.5, -3., -1.],
    [8., 13., -19., -7.],
    [27., 31., -19., -7.],
    [13., 27., -19., -16.],
    [13., 27., -10., -7.],
];
pub(super) fn floor(p: Vec3) -> Option<f32> {
    let q = p - AT;
    SLABS
        .iter()
        .any(|&[a, b, c, d]| (a..=b).contains(&q.x) && (c..=d).contains(&q.z))
        .then_some(AT.y)
}
fn pose(p: Vec3) -> Place {
    Place::new(p.x, p.y, p.z)
}

pub(super) struct Wing {
    pub(super) stone: ossuary::Stone,
    chapel: PreparedMesh,
    handle: PreparedMesh,
    grille: PreparedMesh,
    heart: PreparedMesh,
}

impl Wing {
    pub(super) fn prepare(at: Vec3) -> EngineResult<Self> {
        let mut stone = ossuary::build(at + AT)?;
        let mut m = Mesh::new();
        let slate = rgb(64, 68, 79);
        let brass = rgb(178, 132, 67);
        let iron = rgb(47, 44, 55);
        for [a, b, c, d] in SLABS {
            let p = Vec3::new((a + b) * 0.5, -0.23, (c + d) * 0.5);
            let size = Vec3::new(b - a, 0.46, d - c);
            stone.solids.push((pose(p), size * 0.5));
            if a < 8. && d <= -3. {
                continue;
            }
            m.add_box(p - Vec3::Y * 0.025, size, slate)?;
            let nx = (b - a).ceil() as i32;
            let nz = (d - c).ceil() as i32;
            for x in 0..nx {
                for z in 0..nz {
                    let tint = ((x * 7 + z * 13) % 17) as u8;
                    m.add_box(
                        [a + x as f32 + 0.5, -0.035, c + z as f32 + 0.5],
                        [0.985, 0.07, 0.985],
                        rgb(65 + tint, 66 + tint, 74 + tint),
                    )?;
                }
            }
        }
        let mut block = |p: Vec3, size: Vec3| -> EngineResult<()> {
            stone.solids.push((pose(p), size * 0.5));
            m.add_box(p, size, slate)
        };
        for s in [-1., 1.] {
            block(
                Vec3::new(19.5, 2.9, -13. + s * 6.),
                Vec3::new(23., 6.4, 0.45),
            )?;
            block(
                Vec3::new(20., -2., -13. + s * 3.25),
                Vec3::new(14., 4., 0.5),
            )?;
            block(Vec3::new(20. + s * 7.25, -2., -13.), Vec3::new(0.5, 4., 6.))?;
        }
        block(Vec3::new(31., 2.9, -13.), Vec3::new(0.55, 6.4, 12.))?;
        block(HANDLE + Vec3::Y * 0.47, Vec3::new(0.55, 0.94, 0.55))?;
        m.add_box([19.5, 5.9, -13.], [23., 0.42, 12.], iron)?;
        // The channel is below the promenade. A continuous balustrade
        // keeps the entire wet section out of navigation even during reset.
        stone.solids.push((
            pose(Vec3::new(20., -0.65, -13.)),
            Vec3::new(7.05, 3.35, 3.05),
        ));
        for s in [-1., 1.] {
            for i in 0..=14 {
                let x = 13. + i as f32;
                let z = -13. + s * 3.;
                m.add_box([x, 0.48, z], [0.085, 0.96, 0.085], iron)?;
                m.add_box([x, 0.96, z], [0.12, 0.12, 0.12], brass)?;
                if i % 2 == 0 {
                    m.add_box([x, 2.83, -13. + s * 5.72], [0.48, 5.85, 0.45], slate)?;
                    if s > 0. {
                        m.add_box([x, 5.45, -13.], [0.38, 0.42, 11.5], slate)?;
                    }
                }
            }
            for i in 1..6 {
                m.add_box(
                    [20. + s * 7., 0.48, -16. + i as f32],
                    [0.085, 0.96, 0.085],
                    iron,
                )?;
            }
            for y in [0.26, 0.93] {
                m.add_box([20., y, -13. + s * 3.], [14., 0.08, 0.09], iron)?;
                m.add_box([20. + s * 7., y, -13.], [0.09, 0.08, 6.], iron)?;
            }
            stone.lights.push(
                Lamp::point(
                    at + AT + Vec3::new(20. + s * 6., 2.6, -13.),
                    rgb(144, 196, 250),
                    9.,
                    8.,
                )
                .shadows(false),
            );
        }
        for i in 0..56 {
            let x = (i as f32 + 0.5) * 0.25;
            m.add_box(
                WATER + Vec3::new(x, sluice::bed(x) - 0.25, 0.),
                [0.25, 0.5, 6.],
                slate,
            )?;
        }
        // Split the current at the drowned effigy.
        m.add_box([18., -1.5, -13.], [2., 3., 2.], slate)?;
        m.add_box([18., 0.06, -13.], [2.12, 0.12, 2.12], brass)?;
        for s in [-1., 1.] {
            m.add_box([18., 0.26, -13. + s * 0.37], [1.68, 0.32, 0.58], iron)?;
            m.add_box([17.45, 0.43, -13. + s * 0.37], [0.32, 0.32, 0.32], slate)?;
        }
        for i in -5..=5 {
            let z = -13. + i as f32 * 0.16;
            m.add_box([13.03, -0.8, z], [0.08, 1.3, 0.075], iron)?;
            m.add_box([26.96, -2.36, z], [0.08, 1.35, 0.075], brass)?;
        }
        let mut heart = Mesh::ball(Vec3::ZERO, 0.17, rgb(218, 66, 249))?;
        heart.set_surface_material(SurfaceMaterial {
            emission: 3.6,
            ..SurfaceMaterial::GLOWING
        });
        Ok(Self {
            stone,
            chapel: m.prepare(),
            handle: stone::lever()?.prepare(),
            grille: stone::bars(2.4)?.prepare(),
            heart: heart.prepare(),
        })
    }

    pub(super) fn spawn(self, world: &mut World, host: &Host, at: Vec3) -> EngineResult<Live> {
        let origin = at + AT;
        for lamp in self.stone.lights {
            world.add_lamp(lamp)?;
        }
        world.place_prepared(self.stone.mesh, pose(origin))?;
        world.place_prepared(self.chapel, pose(origin))?;
        world.add_still_water(ossuary::aisle_water(origin)?)?;
        let handle = world.place_prepared(self.handle, pose(origin + HANDLE + Vec3::Y))?;
        let grille = world.place_prepared(self.grille, pose(origin + SHRINE))?;
        let heart = world.place_prepared(self.heart, pose(origin - Vec3::Y * 8.))?;
        world.set_casts_shadow(heart, false)?;
        let mut live = Live {
            origin,
            handle,
            grille,
            heart,
            previous: None,
            lit: false,
            vane: host
                .mobs()
                .find(|m| m.creature == "baron_aldric_vane")
                .map(|m| m.unit),
            water: sluice::Surface::new(origin + WATER),
        };
        live.sync(world, host)?;
        Ok(live)
    }
}

/// Mutate only via Live::sync. These are projections of the replicated host.
pub(super) struct Live {
    water: sluice::Surface,
    origin: Vec3,
    handle: EntityId,
    grille: EntityId,
    heart: EntityId,
    vane: Option<solvane_rules::UnitId>,
    previous: Option<(bool, bool)>,
    lit: bool,
}
impl Live {
    pub(super) fn sync(&mut self, world: &mut World, host: &Host) -> EngineResult<()> {
        let cycle = host.sluice();
        let state = (cycle.active(), cycle.revealed());
        if self.previous != Some(state) {
            world.set_place(
                self.handle,
                pose(self.origin + HANDLE + Vec3::Y).with_pitch_deg(if state.0 {
                    135.
                } else {
                    45.
                }),
            )?;
            world.set_place(
                self.grille,
                pose(self.origin + SHRINE + Vec3::new(0., if state.1 { 4.35 } else { 1.6 }, 0.5)),
            )?;
            self.previous = Some(state);
        }
        let eye = world.camera().eye() - self.origin;
        let nearby = eye.y < 10. && eye.distance_squared(WATER + Vec3::X * 7.) < 36. * 36.;
        self.water.sync(world, cycle, nearby)?;
        let fight = host.fight();
        let flare = self
            .vane
            .and_then(|id| host.mob(id))
            .filter(|m| m.dead_since.is_none() && m.creature == "baron_aldric_vane")
            .and_then(|m| {
                let (ab, _, elapsed, duration) = fight.unit(m.unit).cast_bar(fight.time())?;
                (ab.id == "soul_heart_flare").then_some((m.feet, elapsed / duration.max(0.01)))
            });
        if let Some((feet, t)) = flare {
            world.set_place(
                self.heart,
                pose(Vec3::from_array(feet) + Vec3::Y * 2.65)
                    .with_scale(0.6 + 1.6 * t.clamp(0., 1.)),
            )?;
            self.lit = true;
        } else if self.lit {
            world.set_place(self.heart, pose(self.origin - Vec3::Y * 8.))?;
            self.lit = false;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::Intent;

    /// Arnd (2026-12-18), put beside Baron Vane by the Gate: "the exit of the
    /// room is just black and impassable". The seal still wants the signet
    /// from the aisle, but lifts by hand from the baron's side.
    #[test]
    fn the_vault_seal_never_shuts_anyone_in_with_the_baron() {
        let origin = Vec3::new(2150., 6., 1850.);
        let mut h = Host::new(
            solvane_rules::test_rules(),
            crate::host::OpenGround,
            "Keep",
            vec![],
        );
        install(&mut h, origin).unwrap();
        let door = origin + AT + DOOR.at;
        let aisle = h.join("Ada", (door + Vec3::Z * 1.2).to_array(), 180.);
        let vault = h.join("Bea", (door - Vec3::Z * 1.2).to_array(), 0.);
        assert_eq!(h.mechanism_hint(aisle), Some("Requires House Vane signet"));
        h.apply_intent(aisle, Intent::Interact(DOOR.id.into()));
        assert!(
            !h.mechanism_open(DOOR.id),
            "the aisle side still needs the signet"
        );
        assert_eq!(h.mechanism_hint(vault), Some("Unlock door"));
        h.apply_intent(vault, Intent::Interact(DOOR.id.into()));
        assert!(h.mechanism_open(DOOR.id), "shut in with the baron");
        assert!(
            !h.mechanism_open(KEY),
            "lifting the seal is not finding the signet"
        );
    }
}
