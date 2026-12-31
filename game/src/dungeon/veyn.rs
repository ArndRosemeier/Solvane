//! The cloister, dispensary, nave and reliquary of Saint Veyn. All dimensions are local to the end of Blight Road.
use super::fittings::{boxes, Joinery, Motion, Mounted, Part};
use crate::{
    encounters::{Camp, CreatureLooks, EncounterError, EncountersFile},
    host::{BuiltCover, Host, Mechanism},
    towns::landmarks::beam,
};
use engine::prelude::*;
use solvane_areas::continent::{
    veyn::{Cloister, SITE},
    Continent,
};
use solvane_rules::Rules;

mod bloom;
mod light;
mod prayer;
mod relic;
mod stone;
const RELIQUARY: [f32; 2] = [0., 105.];
pub use solvane_rules::quests::fixtures::NICHE;
const VII: [f32; 2] = [4., 88.17];
const DESCENT: &str = "saint_veyn/descent";
const DRAIN: &str = "saint_veyn/drain";
const STAIR: [f32; 2] = [13., 64.];
const POSTERN: [f32; 2] = [-13., 64.];
const STAIR_WIDTH: f32 = 3.2;

mod votive;
const NAVE: &str = "saint_veyn/nave";
const SCREEN: &str = "saint_veyn/screen";
pub use solvane_rules::quests::fixtures::REGISTER;
const NAVE_GATE: [f32; 2] = [14., 34.];
const SCREEN_GATE: [f32; 2] = [8.2, 33.75];
const BOOKREST: [f32; 2] = [16.4, 56.2];
const VOTIVES: [[f32; 2]; 2] = [[8.3, 51.], [17.7, 51.]];
pub const PYRE: &str = "saint_veyn/taper";
const BOLT: &str = "saint_veyn/garden";
pub use solvane_rules::quests::fixtures::BOOK;
const WIDTH: f32 = 6.;
const HEIGHT: f32 = 3.3;
const GATE: [f32; 2] = [-7., 7.];
const HERB_GATE: [f32; 2] = [-8., 34.];
const HERB_WIDTH: f32 = 4.;
const GLASS_GATE: [f32; 2] = [0.5, 33.18];
const GLASS_WIDTH: f32 = 3.;
const STORE: &str = "saint_veyn/herbs";
const DOOR: &str = "saint_veyn/glass";
pub use solvane_rules::quests::fixtures::SEAL;
const LABEL: [f32; 2] = [-9.77, 50.];
const BEDS: [[f32; 2]; 2] = [[-2.3, 42.], [3.3, 44.]];
const LEDGER: [f32; 2] = [15.8, 24.75];
const TAPER: [f32; 2] = [2., 4.];
const CENTER: [f32; 2] = [0., 17.];
pub const START: [f32; 2] = [0., -20.];
pub const CIRCUIT: &[([f32; 2], Option<&str>)] = &[
    ([0., 3.], Some(PYRE)),
    ([0., 17.], None),
    ([0., 31.], None),
    ([-7., 31.], None),
    ([-7., 9.], Some(BOLT)),
    ([-7., 3.], None),
    ([0., 3.], None),
    ([14., 3.], None),
    ([14., 24.75], Some(BOOK)),
    ([14., 31.], None),
    ([0.5, 31.55], Some(DOOR)),
    ([0.5, 38.], None),
    ([0.5, 50.], None),
    ([-8.75, 50.], Some(SEAL)),
    ([-8., 36.], Some(STORE)),
    ([-8., 31.], None),
    ([14., 31.8], Some(NAVE)),
    ([14., 37.], None),
    ([8.2, 37.], None),
    ([8.2, 35.4], Some(SCREEN)),
    ([13., 37.], None),
    ([13., 48.], None),
    ([10., 51.], None),
    ([16., 51.], None),
    ([15., 56.2], Some(REGISTER)),
    ([15., 54.85], None),
    ([17.82, 54.85], None),
    ([17.82, 62.15], None),
    ([13., 62.15], Some(DESCENT)),
    ([13., 65.8], None),
    ([13., 86.], None),
    ([4., 86.], Some(NICHE)),
    ([-13., 86.], None),
    ([-13., 65.7], Some(DRAIN)),
    ([-13., 86.], None),
    ([0., 86.], None),
    ([0., 80.2], None), // the arch down to the wards
    ([0., 86.], None),
    ([0., 96.], None),
    (RELIQUARY, None),
    ([0., 86.], None),
    ([-13., 86.], None),
    ([-13., 65.7], None),
    ([-13., 62.], None),
    ([-14., 56.], None),
    ([-14., 31.], None),
    ([-7., 31.], None),
    ([-7., 3.], None),
    ([0., 3.], None),
    (START, None),
];

#[derive(Clone, Copy, engine_shelf::Keep)]
struct Site(Cloister);
impl Site {
    fn point(self, u: f32, h: f32, v: f32) -> Vec3 {
        let [x, z] = self.0.world([u, v]);
        Vec3::new(x, self.0.floor() + h, z)
    }
    fn feet(self, [u, v]: [f32; 2]) -> [f32; 3] {
        self.point(u, self.0.floor_at([u, v]), v).to_array()
    }
    fn spread(self, cover: &BuiltCover, source: [f32; 2], offset: Vec3) -> bool {
        cover.contains_spread(
            self.feet(source),
            self.feet([source[0] + offset.x, source[1] + offset.z]),
        )
    }
    fn yaw(self) -> f32 {
        self.0.yaw()
    }
    fn place(self, u: f32, h: f32, v: f32, yaw_deg: f32) -> Place {
        let p = self.point(u, h, v);
        Place::new(p.x, p.y, p.z).with_yaw_deg(self.yaw() + yaw_deg)
    }
}

// Mutate only via Return::install and Return::leaf. Handle, hint, cover and
// animated bars all follow the same inside (+v) face in the road frame.
struct Return {
    id: &'static str,
    at: [f32; 2],
    width: f32,
    hint: &'static str,
}
const RETURNS: [Return; 4] = [
    Return {
        id: DRAIN,
        at: POSTERN,
        width: STAIR_WIDTH,
        hint: "Unbar drainage postern",
    },
    Return {
        id: SCREEN,
        at: SCREEN_GATE,
        width: 5.2,
        hint: "Unbar choir screen",
    },
    Return {
        id: BOLT,
        at: GATE,
        width: WIDTH,
        hint: "Slide garden bolt",
    },
    Return {
        id: STORE,
        at: HERB_GATE,
        width: HERB_WIDTH,
        hint: "Unbar herb store",
    },
];
impl Return {
    fn handle(&self) -> [f32; 2] {
        [self.at[0] - 1., self.at[1] + 0.3]
    }
    fn install(&self, host: &mut Host, s: Site) -> Result<(), String> {
        host.install_mechanism(
            Mechanism::barred(
                self.id,
                s.feet(self.at),
                s.yaw(),
                self.width,
                HEIGHT,
                s.feet(self.handle()),
            )
            .with_hint(self.hint),
        )
    }
}
fn leaf(s: Site, id: &'static str, at: [f32; 2], width: f32, mesh: Mesh) -> Part {
    Part {
        id,
        mesh: mesh.prepare(),
        motion: Motion::Slide(
            [0., HEIGHT + 0.12].map(|h| s.place(at[0], HEIGHT / 2. + h, at[1], 0.)),
        ),
        half: Some(Vec3::new(width / 2., HEIGHT / 2., Mechanism::HALF_DEPTH)),
    }
}

/// Mutate only via Plan::prepare. All hosts share the same static collision.
#[derive(engine_shelf::Keep)]
pub struct Plan {
    stone: stone::Stone,
    light: light::Light,
    blooms: bloom::Beds,
    lamps: votive::Wards,
    sun: prayer::Sun,
    fittings: Joinery,
    rules: SiteRules,
}
#[derive(Clone, engine_shelf::Keep)]
pub struct SiteRules {
    site: Site,
    cover: BuiltCover,
}
impl SiteRules {
    pub fn inside(&self, p: Vec3) -> bool {
        let q = self.site.0;
        q.crypt_floor(p.x, p.z).map_or_else(
            || (p.y - q.floor()).abs() < 2. && q.inside(p.x, p.z),
            |y| (p.y - y).abs() < 2.,
        )
    }
    pub fn install(&self, host: &mut Host) -> Result<(), String> {
        let s = self.site;
        host.install_built_cover(self.cover.clone());
        for gate in RETURNS {
            gate.install(host, s)?;
        }
        host.install_prayer(s.feet(RELIQUARY))?;
        host.install_mechanism(Mechanism::key_source(
            NICHE,s.feet(VII),"Read the plate at VII",
            "stained cuff of Lysa Marr. The dyer never left. A glass tube leads from her niche to the Abbot. Follow the unbroken light when he prays.",
        ))?;
        host.install_votives(VOTIVES.map(|p| s.feet(p)))?;
        host.install_mechanism(Mechanism::key_source(
            REGISTER,
            s.feet(BOOKREST),
            "Read infirmary register",
            "infirmary register. Lysa Marr, dyer of Ashbury. Discharged. No signature. Find VII below the altar.",
        ))?;
        host.install_glasshouse(BEDS.map(|p| s.feet(p)))?;
        host.install_mechanism(Mechanism::key_source(
            SEAL,
            s.feet(LABEL),
            "Inspect sealed delivery label",
            "dispensary seal. These vials went to the choir after quarantine. Use its seal at the choir door. The blue tincture lifts the plague while its candles burn.",
        ))?;
        host.install_mechanism(Mechanism::key_source(
            BOOK,
            s.feet(LEDGER),
            "Read quarantine ledger",
            "quarantine ledger. The last delivery to the dispensary is scratched out.",
        ))?;
        for (id, gate, key, hint, width) in [
            (
                DESCENT,
                STAIR,
                REGISTER,
                "the infirmary register beside the altar",
                STAIR_WIDTH,
            ),
            (
                DOOR,
                GLASS_GATE,
                BOOK,
                "the quarantine ledger in the arcade",
                GLASS_WIDTH,
            ),
            (
                NAVE,
                NAVE_GATE,
                SEAL,
                "the dispensary seal behind the glasshouse",
                GLASS_WIDTH,
            ),
        ] {
            host.install_mechanism(Mechanism::progress_door(
                id,
                s.feet(gate),
                s.yaw(),
                width,
                HEIGHT,
                key,
                hint,
            ))?;
        }
        host.install_pyre(PYRE, s.feet(TAPER), s.feet(CENTER))
    }
    // Turn the spawn offsets, facing and patrol bends with the abbey.
    pub fn patrol(
        &self,
        file: &EncountersFile,
        rules: &Rules,
        looks: &CreatureLooks,
    ) -> Result<Vec<Camp>, EncounterError> {
        file.check_map(SITE, rules, looks)?;
        Ok(self.population_sources(file))
    }

    /// Place authored sources without resolving remote patrols.
    pub fn population_sources(&self, file: &EncountersFile) -> Vec<Camp> {
        let mut camps = file.sources(SITE);
        for camp in &mut camps {
            camp.place_in_site(self.site.0.world(camp.at), self.site.yaw());
        }
        camps
    }
}
impl Plan {
    pub fn prepare(land: &Continent) -> EngineResult<Self> {
        let site =
            Site(land.cloister().ok_or_else(|| {
                EngineError::InvalidValue("Saint Veyn must end Blight Road".into())
            })?);
        let mut stone = stone::Stone::prepare(site)?;
        let fittings = joinery(site, &mut stone)?;
        relic::prepare(site, &mut stone)?;
        let q = site.0;
        let cover = BuiltCover::stepped(boxes(&stone.solids), q.floor(), |x, z| {
            q.crypt_floor(x, z).unwrap_or(q.floor())
        });
        Ok(Self {
            stone,
            light: light::Light::prepare(site, &cover)?,
            sun: prayer::Sun::prepare(site)?,
            lamps: votive::Wards::prepare(site, &cover)?,
            blooms: bloom::Beds::prepare(site, &cover)?,
            fittings,
            rules: SiteRules { site, cover },
        })
    }
    pub fn rules(&self) -> SiteRules {
        self.rules.clone()
    }
    pub fn spawn(self, world: &mut World, host: &Host) -> EngineResult<Yard> {
        self.stone.spawn(world)?;
        Ok(Yard {
            sun: self.sun.spawn(world, host)?,
            parts: self.fittings.spawn(world, host)?,
            fire: self.light.spawn(world, host)?,
            lamps: self.lamps.spawn(world, host)?,
            blooms: self.blooms.spawn(world, host)?,
        })
    }
}
/// Mutate only via Yard::sync, including after a guest snapshot.
pub struct Yard {
    parts: Vec<Mounted>,
    fire: light::Fire,
    sun: prayer::Live,
    lamps: votive::Live,
    blooms: bloom::Live,
}
impl Yard {
    pub fn clicked(&self, entity: EntityId) -> Option<&str> {
        super::fittings::Mounted::clicked(&self.parts, entity)
    }
    pub fn sync(&mut self, world: &mut World, host: &Host, dt: f32) -> EngineResult<()> {
        for part in &mut self.parts {
            part.sync(world, host, dt)?;
        }
        self.sun.sync(world, host)?;
        self.lamps.sync(world, host)?;
        self.blooms.sync(world, host)?;
        self.fire.sync(world, host, dt)
    }
}

// Fit the worn rod to the moving leaf at bake time. The top and the short
// travel through each keeper are polished, with green oxide in the pits.
fn garden_bolt(
    grip: f32,
    width: f32,
    gate: &mut Mesh,
    iron: Color,
    brass: Color,
) -> EngineResult<()> {
    let keepers = [-width * 0.5 + 0.12, -1.34, -0.54];
    let axis = |x| Vec3::new(x, -0.59, 0.154);
    let mut previous = Vec::with_capacity(16);
    for i in 0..=48 {
        let x = -width * 0.5 + (width * 0.5 - 0.32) * i as f32 / 48.;
        let rubbed = keepers.iter().any(|k| (x - k).abs() < 0.105);
        let mut ring = Vec::with_capacity(16);
        for j in 0..16 {
            let t = std::f32::consts::TAU * j as f32 / 16.;
            let n = Vec3::new(0., t.cos(), t.sin());
            let pit = ((i * 37 + j * 13 + i * j * 3) % 71) as f32 / 70.;
            let oxide = if rubbed {
                0.
            } else {
                (pit - 0.67).max(0.) * 2.8
            };
            let tone = rgb(100, 79, 49)
                .lerp(
                    brass,
                    if rubbed {
                        0.94
                    } else {
                        0.24 + 0.5 * n.y.max(0.)
                    },
                )
                .lerp(rgb(52, 126, 111), oxide);
            let id = gate.add_point(axis(x) + n * (0.067 - 0.002 * oxide))?;
            gate.set_point_normal(id, n)?;
            gate.set_point_color(id, tone)?;
            ring.push(id);
        }
        if i > 0 {
            for j in 0..16 {
                let k = (j + 1) % 16;
                gate.add_face(&[previous[j], previous[k], ring[k], ring[j]])?;
            }
        }
        previous = ring;
    }
    for x in keepers {
        gate.add_box([x, -0.59, 0.118], [0.094, 0.26, 0.15], iron)?;
        for y in [-0.69, -0.49] {
            gate.add_box([x, y, 0.199], [0.036, 0.034, 0.023], brass)?;
        }
    }
    for (x, r, w, tone) in [
        (keepers[0], 0.089, 0.102, brass),
        (keepers[1], 0.089, 0.102, brass),
        (keepers[2], 0.089, 0.102, brass),
        (grip, 0.078, 0.084, iron),
        (-0.38, 0.073, 0.03, brass),
        (-0.32, 0.071, 0.038, iron),
    ] {
        gate.append_translated(
            &Mesh::cylinder(Vec3::ZERO, Vec3::X, r, w, 16, tone)?,
            axis(x),
        )?;
    }
    for (y, r, h, tone) in [(-0.74, 0.033, 0.29, brass), (-0.79, 0.054, 0.04, iron)] {
        gate.append_translated(
            &Mesh::cylinder(Vec3::ZERO, Vec3::Y, r, h, 12, tone)?,
            Vec3::new(grip, y, 0.18),
        )?;
    }
    gate.append_translated(
        &Mesh::ball(Vec3::ZERO, 0.105, brass)?,
        Vec3::new(grip, -0.91, 0.18),
    )
}

impl Return {
    fn leaf(&self, s: Site) -> EngineResult<Part> {
        let bronze = rgb(202, 169, 99);
        let iron = rgb(68, 77, 75);
        // Narrow uprights, pointed tracery and an unmistakable horizontal bolt
        // on the garden face. The opposite face offers no interaction.
        let mut gate = Mesh::new();
        for i in -10i32..=10 {
            let x = i as f32 * (self.width - 0.18) / 20.;
            gate.add_box([x, 0., 0.], [0.051, HEIGHT, 0.07], iron)?;
            if i.abs() < 10 {
                for dir in [-1., 1.] {
                    beam(
                        &mut gate,
                        Vec3::new(x, 0.68, 0.),
                        Vec3::new(x + dir * self.width / 20., 1.31, 0.),
                        0.04,
                        iron,
                    )?;
                }
            }
            for y in [-1.4, -0.6, 0.65, 1.47] {
                let patina = ((i * 7).rem_euclid(11) as f32) * 0.045;
                gate.add_box(
                    [x, y, 0.],
                    [0.095, 0.09, 0.16],
                    bronze.lerp(rgb(58, 121, 99), patina),
                )?;
                gate.add_box([x, y, 0.084], [0.026, 0.026, 0.02], iron)?;
            }
        }
        for y in [-1.4, -0.6, 0.65, 1.47] {
            gate.add_box([0., y, 0.], [self.width, 0.08, 0.11], iron)?;
        }
        garden_bolt(
            self.handle()[0] - self.at[0],
            self.width,
            &mut gate,
            iron,
            bronze,
        )?;
        gate.set_surface_material(SurfaceMaterial {
            roughness: 0.39,
            metallic: 0.65,
            ..SurfaceMaterial::METAL
        });
        Ok(leaf(s, self.id, self.at, self.width, gate))
    }
}

// Pale old glass in a copper cage. The party can see the flowers change
// through the locked door without attracting Corvus from the arcade.
fn glass_leaf(s: Site, id: &'static str, at: [f32; 2], side: f32) -> EngineResult<Part> {
    let width = GLASS_WIDTH * 0.5;
    let arm = -side * width * 0.5;
    let mut m = Mesh::new();
    let metal = if id == NAVE {
        rgb(169, 105, 47)
    } else {
        rgb(90, 119, 99)
    };
    for i in 0..=3 {
        let u = (i as f32 - 1.5) * width / 3.;
        m.add_box([u, 0., 0.], [0.06, HEIGHT, 0.07], metal)?;
        if i < 3 {
            m.add_box(
                [u + 0.25, 0., 0.],
                [0.47, HEIGHT, 0.016],
                if id == NAVE {
                    rgb(43, 61, 76).with_alpha(0.68)
                } else {
                    rgb(146, 195, 170).with_alpha(0.16)
                },
            )?;
        }
    }
    for y in [-1.6, -0.65, 0.7, 1.6] {
        m.add_box([0., y, 0.], [width, 0.085, 0.10], metal)?;
    }
    let gold = rgb(211, 148, 69);
    for i in 0..24 {
        let at = |n: i32| {
            let (sn, cs) = (n as f32 * std::f32::consts::TAU / 24.).sin_cos();
            Vec3::new(sn * 0.43, cs * 0.43, -0.085)
        };
        beam(&mut m, at(i), at(i + 1), 0.054, gold)?;
        if i % 3 == 0 {
            beam(&mut m, at(i), Vec3::new(0., 0., -0.085), 0.032, gold)?;
        }
    }
    for (r, depth, z, c) in [
        (0.03, 0.09, -0.04, metal),
        (0.095, 0.09, -0.115, gold),
        (0.043, 0.043, -0.165, metal),
    ] {
        m.append_translated(
            &Mesh::cylinder(Vec3::ZERO, Vec3::Z, r, depth, 16, c)?,
            Vec3::Z * z,
        )?;
    }
    for y in [-1.25, 1.25] {
        m.append_translated(
            &Mesh::cylinder(Vec3::new(-arm, y, 0.), Vec3::Y, 0.072, 0.36, 12, gold)?,
            Vec3::ZERO,
        )?;
    }
    m.add_box([0.75 * arm, -0.36, -0.13], [0.051, 0.39, 0.051], gold)?;
    // The pull stands off the panel on two studs.
    for y in [-0.5, -0.22] {
        m.add_box([0.75 * arm, y, -0.06], [0.03, 0.03, 0.12], metal)?;
    }
    let closed = s.place(at[0] - arm, HEIGHT * 0.5, at[1], 0.);
    Ok(Part {
        id,
        mesh: m.prepare(),
        motion: Motion::Swing {
            closed,
            arm,
            angle: -90. * arm.signum(),
        },
        half: Some(Vec3::new(width * 0.5, HEIGHT * 0.5, Mechanism::HALF_DEPTH)),
    })
}

fn joinery(s: Site, stone: &mut stone::Stone) -> EngineResult<Joinery> {
    let bronze = rgb(202, 169, 99);
    let iron = rgb(68, 77, 75);
    let mut desk = Mesh::new();
    let oak = rgb(88, 50, 33);
    for x in [-0.29, 0.29] {
        for z in [-0.47, 0.47] {
            desk.add_box([x, 0.5, z], [0.09, 0.95, 0.09], oak)?;
            desk.add_box([x, 0.19, z], [0.11, 0.09, 0.11], bronze)?;
        }
    }
    desk.add_box([0., 0.96, 0.], [0.8, 0.1, 1.16], oak)?;
    desk.add_box([0., 1.04, 0.], [0.46, 0.065, 0.72], rgb(91, 26, 18))?;
    for side in [-1., 1.] {
        desk.add_box(
            [0., 1.09, 0.165 * side],
            [0.412, 0.046, 0.318],
            rgb(230, 209, 149),
        )?;
        for j in 0..8 {
            desk.add_box(
                [0.14 - j as f32 * 0.038, 1.115, side * 0.17],
                [0.006, 0.004, 0.22],
                iron,
            )?;
        }
    }
    beam(
        &mut desk,
        Vec3::new(-0.15, 1.12, -0.27),
        Vec3::new(-0.06, 1.12, -0.035),
        0.015,
        rgb(144, 26, 17),
    )?;
    for [u, v] in [LEDGER, BOOKREST] {
        stone
            .pieces
            .push((desk.clone().prepare(), s.place(u, 0., v, 0.)));
    }
    for ([u, v], half) in [
        (BOOKREST, Vec3::new(0.4, 0.55, 0.58)),
        (LEDGER, Vec3::new(0.4, 0.55, 0.58)),
        (TAPER, Vec3::new(0.32, 0.58, 0.32)),
        ([light::BOWL.x, light::BOWL.z], Vec3::new(1.1, 0.47, 1.1)),
    ] {
        stone.solids.push((s.place(u, half.y, v, 0.), half));
    }
    let descent = Return {
        id: DESCENT,
        at: STAIR,
        width: STAIR_WIDTH,
        hint: "",
    };
    let mut parts = vec![descent.leaf(s)?];
    for (id, gate) in [(DOOR, GLASS_GATE), (NAVE, NAVE_GATE)] {
        for side in [-1., 1.] {
            parts.push(glass_leaf(s, id, gate, side)?);
        }
    }
    for gate in RETURNS {
        parts.push(gate.leaf(s)?);
    }
    Ok(Joinery(parts))
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{host::OpenGround, intent::Intent};
    use solvane_rules::save::WorldSave;

    #[test]
    fn one_road_frame_and_shared_latches() {
        let source = include_str!("veyn.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert_eq!(source.matches("Mechanism::barred(").count(), 1);
        assert_eq!(source.matches("land.cloister()").count(), 1);
        for code in [include_str!("veyn/stone.rs"), include_str!("veyn/light.rs")] {
            for bypass in [
                "3950.",
                "blight_road",
                "Mechanism::",
                "install_pyre(",
                "add_body(",
                ".cloister(",
            ] {
                assert!(!code.contains(bypass), "layout or latch bypass {bypass}");
            }
        }
        for gate in RETURNS {
            let at = gate.handle();
            assert!(at[1] > gate.at[1] && (at[0] - gate.at[0]).abs() < gate.width / 2.);
        }
        let wards = include_str!("veyn/votive.rs");
        assert!(wards.contains("host.votive_phases()") && !wards.contains("host.tick("));
        let bloom = include_str!("veyn/bloom.rs");
        assert!(bloom.contains("host.hazard_phase(") && !bloom.contains("host.tick("));
    }

    /// The looks of beasts and of people, as the game has them.
    fn all_looks(data: &std::path::Path) -> CreatureLooks {
        let mut looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        crate::humanoids::HumanoidSpec::load(solvane_base::repo::data())
            .unwrap()
            .register(&mut looks);
        looks
    }

    #[test]
    #[ignore = "slow: physical Saint Veyn circuit with real sight, route, host and patrol"]
    fn veyn_walk() {
        let data = solvane_base::repo::data();
        let land =
            crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap();
        let plan = Plan::prepare(&land).unwrap();
        let rules = plan.rules();
        let s = rules.site;
        let r = solvane_rules::test_rules();
        let mut h = Host::new(r, OpenGround, "Abbey", vec![]);
        rules.install(&mut h).unwrap();
        let looks = all_looks(&data);
        let file = EncountersFile::load(&data.join("encounters.json")).unwrap();
        let camps = rules.patrol(&file, r, &looks).unwrap();
        assert_eq!(camps.len(), 12);
        let dog = &camps[0];
        let path: Vec<_> = dog
            .patrol
            .as_ref()
            .unwrap()
            .route
            .iter()
            .map(|delta| [dog.at[0] + delta[0], dog.at[1] + delta[1]])
            .collect();
        let a = s.0.world([0., 3.]);
        let map = |h: &Host| h.interior_map(s.feet([0., 3.]), false).unwrap();
        let shut = map(&h);
        for pair in path.windows(2) {
            assert!(shut.clear(pair[0], pair[1]), "patrol segment {pair:?}");
            assert!(Vec2::from(a).distance(Vec2::from(pair[1])) > 18.);
        }
        crate::camps::spawn(
            &mut h,
            camps,
            &looks,
            |x, z| land.height(x, z),
            |x, z, _| Ok(s.0.crypt_floor(x, z).unwrap_or_else(|| land.height(x, z))),
        )
        .unwrap();
        assert!(h.patrol(0).is_some());
        let who = h.join("Ada", s.feet([-7., 6.]), s.yaw());
        assert!(h.near_mechanism(who).is_none());
        h.apply_intent(who, Intent::Interact(BOLT.into()));
        assert!(!h.mechanism_open(BOLT));
        let [gx, gz] = s.0.world(GATE);
        assert!(shut.blocked(gx, gz));
        let approach = s.0.world([-7., 4.]);
        let garden = s.0.world([-7., 10.]);
        let detour = shut.path(approach, garden, 40000).unwrap();
        assert!(
            detour
                .iter()
                .any(|&p| Vec2::from(p).distance(Vec2::from(approach)) > 22.),
            "bypass {detour:?}"
        );
        assert!(crate::world_map::Floor::at(&h, s.feet([14., 15.]), None, true, &Default::default()).is_some());
        assert!(rules
            .cover
            .test_path(s.point(0., 0., 3.), s.point(14., 0., 31.))
            .is_some());
        assert!(!rules
            .cover
            .blocks(s.point(0., 1.6, 3.), s.point(0., 3., 32.)));
        assert!(!rules
            .cover
            .blocks(s.point(0., 1.6, 3.), s.point(8., 3., 32.)));
        let matron = h
            .mobs()
            .find(|m| m.creature == "blight_swollen_matron")
            .unwrap()
            .unit;
        h.put_player(who, s.feet([14., 31.8]), s.yaw());
        assert_eq!(h.near_mechanism(who), Some(NAVE));
        assert!(!h.fight().sees(matron, h.player(who).unwrap().unit));
        h.apply_intent(who, Intent::Interact(NAVE.into()));
        assert!(!h.mechanism_open(NAVE));
        h.put_player(who, s.feet([8.2, 32.]), s.yaw());
        h.apply_intent(who, Intent::Interact(SCREEN.into()));
        assert!(!h.mechanism_open(SCREEN));
        let entry = s.feet([0.5, 31.55]);
        let boss = h
            .mobs()
            .find(|mob| mob.creature == "apothecary_general_corvus")
            .unwrap()
            .unit;
        let walker = h.player(who).unwrap().unit;
        h.put_player(who, entry, s.yaw());
        assert!(
            !h.fight().sees(boss, walker),
            "the glasshouse must not pull into the lower-level yard"
        );
        assert_eq!(h.near_mechanism(who), Some(DOOR));
        h.apply_intent(who, Intent::Interact(DOOR.into()));
        assert!(!h.mechanism_open(DOOR));
        h.put_player(who, s.feet([-8., 32.]), s.yaw());
        h.apply_intent(who, Intent::Interact(STORE.into()));
        assert!(!h.mechanism_open(STORE));
        for g in [GLASS_GATE, HERB_GATE, NAVE_GATE, SCREEN_GATE] {
            let [x, z] = s.0.world(g);
            assert!(shut.blocked(x, z));
        }
        // An arrival from Ashbury cannot skip the register or lift
        // the drain from the hillside, even by sending the right id.
        for (uv, id) in [([13., 62.15], DESCENT), ([-13., 62.], DRAIN)] {
            h.put_player(who, s.feet(uv), s.yaw());
            h.apply_intent(who, Intent::Interact(id.into()));
            assert!(!h.mechanism_open(id));
        }
        let abbot = h.mobs().find(|m| m.creature == "abbot_veyn").unwrap().unit;
        assert!(
            Vec3::from(h.fight().unit(abbot).pos()).distance(Vec3::from(s.feet(RELIQUARY))) < 0.3
        );
        assert!(h.interior_map(s.feet(RELIQUARY), false).is_some());
        h.put_player(who, s.feet([9., 86.]), s.yaw());
        assert!(
            !h.fight().sees(abbot, walker),
            "Veyn must not pull across the ossuary"
        );
        let mut world = World::new();
        // Road profile sampled in half-metre slices. Inside, use only
        // the actual paving, piers, ceiling, props and moving gate.
        for i in 0..44 {
            let v = -21.75 + i as f32 * 0.5;
            let [x, z] = s.0.world([0., v]);
            let y = land.height(x, z) - s.0.floor();
            world
                .add_collider_box(s.place(0., y - 0.25, v, 0.), Vec3::new(3., 0.25, 0.25))
                .unwrap();
        }
        let mut live = plan.spawn(&mut world, &h).unwrap();
        let [x, z] = s.0.world(START);
        let me = world.spawn_pivot(Place::new(x, land.height(x, z) + 0.08, z));
        world.add_character(me, Character::default()).unwrap();
        world.tick_physics(1. / 60.);
        let forward = (s.point(0., 0., 5.) - s.point(0., 0., 0.)).normalize();
        for (u, v) in [(0., 1.), (-7., 6.)] {
            let pivot = s.point(u, 1.55, v);
            for h in [0.1, 1.45] {
                let arm = -forward * 3.5 + Vec3::Y * h;
                let eye = crate::camera::eye(&world, me, pivot, arm, Vec3::Y);
                assert!(eye.distance(pivot + arm) < 0.05, "camera {u} {v} {eye:?}");
            }
        }
        let feet = |world: &World| world.world_transform(me).unwrap().w_axis.truncate();
        let walk = |world: &mut World, target: Vec3| {
            for _ in 0..650 {
                let mut d = target - feet(world);
                d.y = 0.;
                if d.length() < 0.13 {
                    break;
                }
                world.walk(me, d.normalize() * 4.).unwrap();
                world.tick_physics(1. / 60.);
            }
            let p = feet(world);
            assert!(p.distance(target) < 0.32, "at {p:?}, goal {target:?}");
        };
        let mut prior = START;
        for &(uv, id) in CIRCUIT {
            let end = Vec3::from(s.feet(uv));
            walk(&mut world, end);
            let mut follower = Vec3::from(s.feet(prior));
            follower.y += 0.04;
            for _ in 0..400 {
                let mut d = end - follower;
                d.y = 0.;
                if d.length() < 0.14 {
                    break;
                }
                let (next, _) = crate::land::walk_body(
                    &world,
                    follower,
                    (d.normalize() * 4.).to_array(),
                    0.025,
                    crate::land::BODY_RADIUS_M,
                );
                follower = next;
                follower.y =
                    s.0.crypt_floor(next.x, next.z)
                        .unwrap_or_else(|| land.height(next.x, next.z))
                        + 0.04;
            }
            assert!(
                follower.distance(end) < 0.25,
                "follower {follower} on {prior:?} -> {uv:?}"
            );
            prior = uv;
            if let Some(id) = id {
                h.put_player(who, feet(&world).to_array(), s.yaw());
                assert_eq!(h.near_mechanism(who), Some(id));
                // Aim a real physics ray at the near leaf, including from the
                // inside face of each grille, then use exactly that latch.
                let clicked = match id {
                    DOOR | NAVE | DESCENT => Some(forward),
                    BOLT | STORE | SCREEN | DRAIN => Some(-forward),
                    _ => None,
                };
                if let Some(dir) = clicked {
                    let eye = feet(&world) + Vec3::Y * 1.35;
                    let ray = (dir + Vec3::Y.cross(dir) * 0.18).normalize();
                    let hit = world
                        .cast_ray_ignoring(eye, ray, 4., me)
                        .expect("shut leaf");
                    let chosen = live
                        .clicked(hit.entity.expect("moving body"))
                        .expect("door");
                    assert_eq!(chosen, id);
                    h.apply_intent(who, Intent::Interact(chosen.into()));
                } else {
                    h.apply_intent(who, Intent::Interact(id.into()));
                }
                if id == PYRE {
                    assert!(h.pyre_remaining(id) > 0.)
                } else {
                    assert!(h.mechanism_open(id))
                }
                for _ in 0..75 {
                    live.sync(&mut world, &h, 1. / 60.).unwrap();
                    world.tick_physics(1. / 60.);
                }
                if id == NAVE {
                    assert!(
                        h.fight().sees(matron, walker),
                        "open nave must reveal the altar"
                    );
                }
                if id == DOOR {
                    assert!(
                        h.fight().sees(boss, walker),
                        "opening the door restores sight to the aisle"
                    );
                }
                if id == BOLT {
                    let open = map(&h);
                    assert!(!open.blocked(gx, gz) && open.clear(approach, garden));
                    assert!(shut.blocked(gx, gz));
                }
            }
        }
        for &(uv, _) in CIRCUIT.iter().rev().skip(1) {
            walk(&mut world, Vec3::from(s.feet(uv)));
        }
        walk(&mut world, Vec3::from(s.feet(START)));
        // A wiped party can re-enter without repeating the investigation.
        // Join after the original players have returned to the road.
        let guest = h.join("Beren", s.feet(RELIQUARY), s.yaw());
        for seat in [who, guest] {
            h.set_home(seat, s.feet(START));
            h.put_player(seat, s.feet(RELIQUARY), s.yaw());
            h.apply_intent(seat, Intent::Cheat(crate::intent::Cheat::Die));
            h.apply_intent(seat, Intent::Release);
            assert_eq!(h.player(seat).unwrap().feet, s.feet(START));
        }
        let snap = crate::host::Publisher::new().snapshot(&h, 0.);
        let mut guest_host =
            Host::from_snapshot(r, OpenGround, "Abbey", vec![], None, &snap, guest).unwrap();
        rules.install(&mut guest_host).unwrap();
        let lower = guest_host.interior_map(s.feet(RELIQUARY), false).unwrap();
        assert!(
            lower
                .path(s.0.world([-13., 62.]), s.0.world(RELIQUARY), 40000)
                .is_some(),
            "postern recovery"
        );
        assert!(
            lower
                .path(s.0.world([13., 62.]), s.0.world(RELIQUARY), 40000)
                .is_some(),
            "altar recovery"
        );
        let save = h.world_save(WorldSave::new("Abbey", "test", 0), 0., 0, "test");
        let mut again = Host::new(r, OpenGround, "Abbey", vec![]);
        again.restore_world(&WorldSave::from_json(&save.to_json(), "test").unwrap());
        rules.install(&mut again).unwrap();
        assert!(again.mechanism_open(BOLT) && again.mechanism_open(BOOK));
        assert!(!map(&again).blocked(gx, gz));
        for id in [
            DOOR, SEAL, STORE, NAVE, SCREEN, REGISTER, DESCENT, NICHE, DRAIN,
        ] {
            assert!(
                again.mechanism_open(id) && guest_host.mechanism_open(id),
                "{id}"
            );
        }
        for g in [GLASS_GATE, HERB_GATE, NAVE_GATE, SCREEN_GATE] {
            let [x, z] = s.0.world(g);
            assert!(!map(&again).blocked(x, z));
        }
    }
}
