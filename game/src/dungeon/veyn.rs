//! The first circuit of Saint Veyn. All dimensions are local to the end of Blight Road.
use super::fittings::{boxes, Joinery, Mounted, Part};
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

mod light;
mod stone;
pub const PYRE: &str = "saint_veyn/taper";
const BOLT: &str = "saint_veyn/garden";
const BOOK: &str = "saint_veyn/ledger";
const WIDTH: f32 = 6.;
const HEIGHT: f32 = 3.3;
const GATE: [f32; 2] = [-7., 7.];
const LEDGER: [f32; 2] = [15.8, 24.75];
const HANDLE: [f32; 2] = [-8., 7.3];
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
    ([0., 31.], None),
    ([-7., 31.], None),
    ([-7., 3.], None),
    ([0., 3.], None),
    (START, None),
];

#[derive(Clone, Copy)]
struct Site(Cloister);
impl Site {
    fn point(self, u: f32, h: f32, v: f32) -> Vec3 {
        let [x, z] = self.0.world([u, v]);
        Vec3::new(x, self.0.floor() + h, z)
    }
    fn feet(self, [u, v]: [f32; 2]) -> [f32; 3] {
        self.point(u, 0., v).to_array()
    }
    fn yaw(self) -> f32 {
        self.0.yaw()
    }
    fn place(self, u: f32, h: f32, v: f32, yaw_deg: f32) -> Place {
        let p = self.point(u, h, v);
        Place::new(p.x, p.y, p.z).with_yaw_deg(self.yaw() + yaw_deg)
    }
    fn gate(self) -> [Place; 2] {
        [0., HEIGHT + 0.12].map(|rise| self.place(GATE[0], HEIGHT / 2. + rise, GATE[1], 0.))
    }
}

/// Mutate only via Plan::prepare. All hosts share the same static collision.
pub struct Plan {
    stone: stone::Stone,
    light: light::Light,
    fittings: Joinery,
    rules: SiteRules,
}
#[derive(Clone)]
pub struct SiteRules {
    site: Site,
    cover: BuiltCover,
}
impl SiteRules {
    pub fn inside(&self, p: Vec3) -> bool {
        (p.y - self.site.0.floor()).abs() < 2. && self.site.0.inside(p.x, p.z)
    }
    pub fn install(&self, host: &mut Host) -> Result<(), String> {
        let s = self.site;
        host.install_built_cover(self.cover.clone());
        host.install_mechanism(
            Mechanism::barred(BOLT, s.feet(GATE), s.yaw(), WIDTH, HEIGHT, s.feet(HANDLE))
                .with_hint("Slide garden bolt"),
        )?;
        host.install_mechanism(Mechanism::key_source(
            BOOK,
            s.feet(LEDGER),
            "Read quarantine ledger",
            "quarantine ledger. The last delivery to the dispensary is scratched out.",
        ))?;
        host.install_pyre(PYRE, s.feet(TAPER), s.feet(CENTER))
    }
    // A patrol's waypoints are offsets in the map frame. Keep the formation in
    // its own frame, but turn the route with the building, including its bends.
    pub fn patrol(
        &self,
        file: &EncountersFile,
        rules: &Rules,
        looks: &CreatureLooks,
    ) -> Result<Vec<Camp>, EncounterError> {
        let mut camps = file.camps(SITE, rules, looks)?;
        for camp in &mut camps {
            let uv = Vec2::from(camp.at);
            camp.at = self.site.0.world(camp.at);
            if let Some(patrol) = &mut camp.patrol {
                for pt in &mut patrol.route {
                    let pos = self.site.0.world((uv + Vec2::from(*pt)).to_array());
                    *pt = (Vec2::from(pos) - Vec2::from(camp.at)).to_array();
                }
            }
        }
        Ok(camps)
    }
}
impl Plan {
    pub fn prepare(land: &Continent) -> EngineResult<Self> {
        let site =
            Site(land.cloister().ok_or_else(|| {
                EngineError::InvalidValue("Saint Veyn must end Blight Road".into())
            })?);
        let mut stone = stone::Stone::prepare(site)?;
        let light = light::Light::prepare(site)?;
        let fittings = joinery(site, &mut stone)?;
        let cover = BuiltCover::new(boxes(&stone.solids), site.0.floor());
        Ok(Self {
            stone,
            light,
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
            parts: self.fittings.spawn(world, host)?,
            fire: self.light.spawn(world, host)?,
        })
    }
}
/// Mutate only via Yard::sync, including after a guest snapshot.
pub struct Yard {
    parts: Vec<Mounted>,
    fire: light::Fire,
}
impl Yard {
    pub fn sync(&mut self, world: &mut World, host: &Host, dt: f32) -> EngineResult<()> {
        for part in &mut self.parts {
            part.sync(world, host)?;
        }
        self.fire.sync(world, host, dt)
    }
}

// Fit the worn rod to the moving leaf at bake time. The top and the short
// travel through each keeper are polished, with green oxide in the pits.
fn garden_bolt(gate: &mut Mesh, iron: Color, brass: Color) -> EngineResult<()> {
    let grip = HANDLE[0] - GATE[0];
    let keepers = [-WIDTH * 0.5 + 0.12, -1.34, -0.54];
    let axis = |x| Vec3::new(x, -0.59, 0.154);
    let mut previous = Vec::with_capacity(16);
    for i in 0..=48 {
        let x = -WIDTH * 0.5 + (WIDTH * 0.5 - 0.32) * i as f32 / 48.;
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

fn joinery(s: Site, stone: &mut stone::Stone) -> EngineResult<Joinery> {
    let bronze = rgb(202, 169, 99);
    let iron = rgb(68, 77, 75);
    // Narrow uprights, pointed tracery and an unmistakable horizontal bolt
    // on the garden face. The opposite face offers no interaction.
    let mut gate = Mesh::new();
    for i in -10i32..=10 {
        let x = i as f32 * (WIDTH - 0.18) / 20.;
        gate.add_box([x, 0., 0.], [0.051, HEIGHT, 0.07], iron)?;
        if i.abs() < 10 {
            for dir in [-1., 1.] {
                beam(
                    &mut gate,
                    Vec3::new(x, 0.68, 0.),
                    Vec3::new(x + dir * 0.29, 1.31, 0.),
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
        gate.add_box([0., y, 0.], [WIDTH, 0.08, 0.11], iron)?;
    }
    garden_bolt(&mut gate, iron, bronze)?;
    gate.set_surface_material(SurfaceMaterial {
        roughness: 0.39,
        metallic: 0.65,
        ..SurfaceMaterial::METAL
    });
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
    stone
        .pieces
        .push((desk.prepare(), s.place(LEDGER[0], 0., LEDGER[1], 0.)));
    for ([u, v], half) in [
        (LEDGER, Vec3::new(0.4, 0.55, 0.58)),
        (TAPER, Vec3::new(0.32, 0.58, 0.32)),
        ([light::BOWL.x, light::BOWL.z], Vec3::new(1.1, 0.47, 1.1)),
    ] {
        stone.solids.push((s.place(u, half.y, v, 0.), half));
    }
    Ok(Joinery(vec![Part {
        id: BOLT,
        mesh: gate.prepare(),
        poses: s.gate(),
        half: Some(gate_half()),
    }]))
}
fn gate_half() -> Vec3 {
    Vec3::new(WIDTH / 2., HEIGHT / 2., Mechanism::HALF_DEPTH)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{host::OpenGround, intent::Intent};
    use solvane_rules::save::WorldSave;

    #[test]
    fn one_road_frame_and_one_latch() {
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
        assert!(gate_half().x * 2. == WIDTH && gate_half().z == Mechanism::HALF_DEPTH);
        assert!(HANDLE[1] > GATE[1] && (HANDLE[0] - GATE[0]).abs() < WIDTH / 2.);
    }

    #[test]
    #[ignore = "slow: physical Saint Veyn circuit with real sight, route, host and patrol"]
    fn veyn_walk() {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let land =
            crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap();
        let plan = Plan::prepare(&land).unwrap();
        let rules = plan.rules();
        let s = rules.site;
        let r = crate::dungeon::host_rules();
        let mut h = Host::new(r, OpenGround, "Abbey", vec![]);
        rules.install(&mut h).unwrap();
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
        let file = EncountersFile::load(&data.join("encounters.json")).unwrap();
        let camps = rules.patrol(&file, r, &looks).unwrap();
        assert_eq!(camps.len(), 1);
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
            |x, z, _| Ok(land.height(x, z)),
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
        assert!(crate::world_map::Floor::at(&h, s.feet([14., 15.]), None, true).is_some());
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
                let eye = crate::camera::eye(&world, me, pivot, arm);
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
                follower.y = land.height(next.x, next.z) + 0.04;
            }
            assert!(
                follower.distance(end) < 0.25,
                "follower {follower} on {prior:?} -> {uv:?}"
            );
            prior = uv;
            if let Some(id) = id {
                h.put_player(who, feet(&world).to_array(), s.yaw());
                assert_eq!(h.near_mechanism(who), Some(id));
                h.apply_intent(who, Intent::Interact(id.into()));
                if id == PYRE {
                    assert!(h.pyre_remaining(id) > 0.)
                } else {
                    assert!(h.mechanism_open(id))
                }
                live.sync(&mut world, &h, 0.016).unwrap();
                world.tick_physics(1. / 60.);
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
        let save = h.world_save(WorldSave::new("Abbey", "test", 0), 0., 0, "test");
        let mut again = Host::new(r, OpenGround, "Abbey", vec![]);
        again.restore_world(&WorldSave::from_json(&save.to_json(), "test").unwrap());
        rules.install(&mut again).unwrap();
        assert!(again.mechanism_open(BOLT) && again.mechanism_open(BOOK));
        assert!(!map(&again).blocked(gx, gz));
    }
}
