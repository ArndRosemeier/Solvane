//! Duskhollow's first circuit. All dimensions in metres around the map pin.
//! Local +Z leads from Fen Road through the gate and into the yard.
use crate::host::{BuiltCover, Host, Mechanism};
use engine::masonry::{Architecture, Masonry};
use engine::prelude::*;
use engine::settlement::solids::SolidBox;
use solvane_areas::continent::Continent;

pub mod access;
pub mod crypt;
mod ossuary;
mod stone;
mod vault;
use stone::Builder;

pub const SITE: &str = "duskhollow_keep";
const LIBRARY_X: f32 = 7.8;
const GATE: &str = "duskhollow_keep/portcullis";
const TOWER: Vec3 = Vec3::new(-15., 0., 13.5);
const ENTRY: Vec3 = Vec3::new(0., 0., -10.);
const LEVER: Vec3 = Vec3::new(3., 0., -4.25);
const SPAN: f32 = 4.;
const BAR_HEIGHT: f32 = 3.2;
const SPRING: f32 = 3.;
const PASSAGE: f32 = 5.;

#[derive(Clone, Copy)]
pub(crate) struct Site(Vec3);

impl Site {
    pub(crate) fn find(land: &Continent) -> Option<Self> {
        let [x, z] = land.map.places.iter().find(|p| p.id == SITE)?.at;
        Some(Self(Vec3::new(x, land.height(x, z), z)))
    }

    /// The road splits in front of the bars and rejoins in the yard. Paint
    /// and grass both use this footprint, including the path to the postern.
    pub(crate) fn paving(self, x: f32, z: f32) -> f32 {
        let p = Vec2::new(x - self.0.x, z - self.0.z);
        if p.x.abs() > 21. || !(-34. ..=67.).contains(&p.y) {
            return 0.;
        }
        let lane = |cx: f32, cz: f32, rx: f32, rz: f32| {
            let d = (p - Vec2::new(cx, cz)).abs() - Vec2::new(rx, rz);
            (1. - d.max_element()).clamp(0., 1.)
        };
        let axis = lane((p.y / 11.).min(0.), -9., 2.15, 23.);
        let branch = lane(-6., -15., 7., 1.45).max(lane(-12., -7.5, 1.35, 7.5));
        let yard = lane(0., 4., 14., 6.);
        // The grass pass samples the original surface, even over an excavation.
        let stairwell = lane(crypt::ENTRY_X, 3., 3., 12.);
        axis.max(branch)
            .max(yard * 0.86)
            .max(stairwell)
            .max(lane(0., 29.5, 12.5, 12.))
            .max(lane(0., 53., 11.5, 12.5))
    }

    pub(crate) fn clear(self, x: f32, z: f32) -> bool {
        (x - self.0.x).abs() < 22. && (-16. ..67.).contains(&(z - self.0.z))
    }
}

/// Mutate only via Plan::prepare, then share the cover with every host.
pub struct Plan {
    at: Vec3,
    pieces: Vec<(PreparedMesh, Place)>,
    solids: Vec<(Place, Vec3)>,
    openings: Vec<[Vec3; 4]>,
    joinery: access::Joinery,
    fittings: PreparedMesh,
    banquet_detail: PreparedMesh,
    library_detail: PreparedMesh,
    library_door: [Vec3; 4],
    fires: Vec<(Vec3, bool)>,
    stair_doors: Vec<[Vec3; 4]>,
    rules: SiteRules,
    vault: vault::Wing,
}

#[derive(Clone)]
pub struct SiteRules {
    at: Vec3,
    cover: BuiltCover,
    below: BuiltCover,
}

impl SiteRules {
    pub(crate) fn wonder_frame(&self, offset: Vec3) -> (Vec3, BuiltCover) {
        let cover = if vault::floor(offset).is_some() {
            &self.below
        } else {
            &self.cover
        };
        (self.at + offset, cover.clone())
    }

    pub fn install(&self, host: &mut Host) -> Result<(), String> {
        host.install_built_cover(self.cover.clone());
        host.install_built_cover(self.below.clone());
        vault::install(host, self.at)?;
        access::install(host, self.at)
    }
}

impl Plan {
    pub fn prepare(land: &Continent) -> EngineResult<Self> {
        let at = Site::find(land)
            .ok_or_else(|| EngineError::InvalidValue("missing Duskhollow site".into()))?
            .0;
        let mut b = Builder::new(at)?;
        b.court()?;
        let boxes = |parts: &[(Place, Vec3)]| {
            parts
                .iter()
                .map(|(p, h)| SolidBox {
                    center: p.position.to_array().map(f64::from),
                    half: h.to_array().map(f64::from),
                    yaw_deg: p.yaw_degrees.into(),
                    pitch_deg: -f64::from(p.pitch_degrees),
                })
                .collect::<Vec<_>>()
        };
        let cover = BuiltCover::stepped(boxes(&b.solids), at.y, |x, z| {
            Site(at).stair_floor([x, at.y - 12., z]).unwrap_or(at.y)
        });
        let mut vault = vault::Wing::prepare(at)?;
        for (p, _) in &mut vault.stone.solids {
            p.position += at + vault::AT;
        }
        let below = BuiltCover::new(boxes(&vault.stone.solids), at.y + crypt::DEPTH);
        b.solids.append(&mut vault.stone.solids);
        Ok(Self {
            at,
            vault,
            pieces: b.pieces,
            solids: b.solids,
            openings: b.openings,
            joinery: access::Joinery::prepare(at)?,
            fittings: b.fittings.prepare(),
            banquet_detail: b.banquet_detail.prepare(),
            library_detail: b.library_detail.prepare(),
            library_door: b.library_door.expect("hall connects to library"),
            fires: b.fires,
            stair_doors: b.stair_doors,
            rules: SiteRules { at, cover, below },
        })
    }

    pub fn fires(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.fires.iter().map(|f| f.0)
    }

    pub fn rules(&self) -> SiteRules {
        self.rules.clone()
    }

    pub fn spawn(self, world: &mut World, host: &Host) -> EngineResult<Gatehouse> {
        for (mesh, place) in self.pieces {
            let lod = world.spawn_lod_prepared(vec![(mesh, 520.)])?;
            world.set_lod_places(lod, &[place])?;
        }
        for (place, half) in self.solids {
            world.add_collider_box(place, half)?;
        }
        let at = self.at;
        let room = world.add_room(Room::new(
            at + ENTRY + Vec3::new(0., 2.85, PASSAGE * 0.5),
            Vec3::new(2.4, 2.95, PASSAGE * 0.5),
        ))?;
        for corners in self.openings {
            world.add_opening(Opening::door(room, None, corners), true)?;
            let into = if corners[0].z < at.z + ENTRY.z + PASSAGE * 0.5 {
                Vec3::Z
            } else {
                -Vec3::Z
            };
            world.add_rain_breach(
                RainBreach::new(
                    (corners[0] + corners[1]) * 0.5 + Vec3::Y * (SPRING * 0.5),
                    into,
                    Vec2::new(SPAN, SPRING),
                )
                .strength(0.35),
            )?;
        }
        let fittings = world.place_prepared(self.fittings, Place::new(at.x, at.y, at.z))?;
        world.set_room(fittings, Some(room))?;
        world.add_lamp(Lamp::point(
            at + TOWER + Vec3::Y * 16.4,
            rgb(119, 181, 255),
            20.,
            9.,
        ))?;
        world.add_lamp(
            Lamp::point(at + access::KEY + Vec3::Y * 1.6, rgb(255, 190, 96), 3., 3.).shadows(false),
        )?;
        let stair = world.add_room(Room::new(
            at + Vec3::new(crypt::ENTRY_X, -1.7, 3.2),
            Vec3::new(2.1, 9.45, 11.15),
        ))?;
        for corners in self.stair_doors {
            world.add_opening(Opening::door(stair, None, corners), true)?;
            if corners[0].z > at.z {
                world.add_rain_breach(
                    RainBreach::new(
                        (corners[0] + corners[1]) * 0.5 + Vec3::Y * 1.35,
                        -Vec3::Z,
                        Vec2::new(3.7, 2.7),
                    )
                    .strength(0.35),
                )?;
            }
        }
        world.add_lamp(
            Lamp::point(
                at + Vec3::new(crypt::ENTRY_X, crypt::DEPTH + 2., crypt::CELL - 3.),
                rgb(154, 133, 248),
                12.,
                8.,
            )
            .shadows(false),
        )?;
        for (fire, shadow) in self.fires {
            // The high wall sconces only light the handles and immediate
            // path. Reserve shadow maps for the pair of approach braziers.
            let flame = Lamp::fire(fire + Vec3::Y * 0.4);
            world.add_lamp(if !shadow {
                flame.range(5.).intensity(7.).shadows(false)
            } else {
                flame.range(12.).intensity(13.)
            })?;
            world
                .particles_mut()
                .start(ParticleEmitter::flames(fire, 0.86))?;
        }
        let hall = world.add_room(Room::new(
            at + Vec3::new(0., 7.3, 29.4),
            Vec3::new(11.4, 7.4, 11.4),
        ))?;
        let detail = world.place_prepared(self.banquet_detail, Place::new(at.x, at.y, at.z))?;
        world.set_room(detail, Some(hall))?;
        for corners in stone::hall::windows().chain([stone::hall::BREACH]) {
            let center = corners.iter().copied().sum::<Vec3>() * 0.25;
            world.add_opening(Opening::door(hall, None, corners.map(|q| at + q)), true)?;
            let into = if center.y > 11. {
                -Vec3::Y
            } else if center.z > 39. {
                -Vec3::Z
            } else {
                -Vec3::X * center.x.signum()
            };
            // Only shattered panes on the windward wall and the open roof admit rain.
            if center.y > 11. || (center.x > 10. && (center.z - 29.5).abs() < 0.5) {
                let size = Vec2::new(
                    corners[0].distance(corners[1]),
                    corners[1].distance(corners[2]),
                );
                world.add_rain_breach(
                    RainBreach::new(at + center, into, size * 0.8).strength(0.52),
                )?;
            }
        }
        let library = world.add_room(Room::new(
            at + Vec3::new(0., 9.2, 52.75),
            Vec3::new(10.5, 9.35, 11.95),
        ))?;
        world.add_opening(Opening::door(hall, Some(library), self.library_door), true)?;
        let books = world.place_prepared(self.library_detail, Place::new(at.x, at.y, at.z))?;
        world.set_room(books, Some(library))?;
        for aperture in stone::library::windows().chain([stone::library::BREACH]) {
            world.add_opening(Opening::door(library, None, aperture.map(|v| v + at)), true)?;
            let center = aperture.iter().copied().sum::<Vec3>() * 0.25;
            let roof = aperture == stone::library::BREACH;
            if roof || (center.x < -10. && (center.z - 53.).abs() < 0.1) {
                let into = if roof { -Vec3::Y } else { Vec3::X };
                let size = Vec2::new(
                    aperture[0].distance(aperture[1]),
                    aperture[1].distance(aperture[2]),
                );
                world.add_rain_breach(
                    RainBreach::new(at + center, into, size * 0.74).strength(0.55),
                )?;
            }
        }
        // Short pools of candlelight keep book spines legible without lifting the whole room.
        for x in [-4., 4.] {
            for (height, z) in [(2.6, 49.05), (7.1, 58.05)] {
                world.add_lamp(
                    Lamp::point(at + Vec3::new(x, height, z), rgb(255, 176, 98), 6., 4.7)
                        .shadows(false),
                )?;
            }
        }
        world.add_lamp(
            Lamp::point(
                at + stone::library::MOUTH - Vec3::Y,
                rgb(142, 195, 255),
                18.,
                11.,
            )
            .shadows(false),
        )?;
        for (xyz, cool) in [
            ([0., 2.4, 24.5], false),
            ([0., 2.65, 32.8], false),
            ([-9., 2.1, 24.5], false),
            ([0., 5., 39.], true),
            ([-4., 7., 30.], true),
        ] {
            let (colour, power, reach) = if cool {
                (rgb(126, 182, 251), 18., 11.)
            } else {
                (rgb(255, 176, 98), 8., 6.5)
            };
            world.add_lamp(
                Lamp::point(at + Vec3::from_array(xyz), colour, power, reach).shadows(false),
            )?;
        }
        let open = host.mechanism_open(access::DOOR);
        let high = world.add_opening(Opening::door(hall, None, access::HIGH.corners(at)), open)?;
        // A locked grille blocks bodies but admits sight.
        world.add_opening(Opening::door(hall, None, access::LOW.corners(at)), true)?;
        Ok(Gatehouse {
            vault: self.vault.spawn(world, host, at)?,
            parts: self.joinery.spawn(world, host)?,
            bell_keeper: host
                .mobs()
                .find(|m| m.creature == "lady_isolde")
                .map(|m| m.unit),
            high,
            open,
        })
    }
}

/// Mutate only via Gatehouse::sync after a host update.
pub struct Gatehouse {
    vault: vault::Live,
    parts: Vec<access::Mounted>,
    bell_keeper: Option<solvane_rules::UnitId>,
    high: OpeningId,
    open: bool,
}

impl Gatehouse {
    pub fn sync(&mut self, world: &mut World, host: &Host) -> EngineResult<()> {
        self.vault.sync(world, host)?;
        world.set_glow_channel(stone::hall::TOAST, stone::hall::pulse(host.time_s()), None)?;
        let fight = host.fight();
        let toll = self
            .bell_keeper
            .and_then(|id| host.mob(id))
            .filter(|m| m.creature == "lady_isolde" && m.dead_since.is_none())
            .and_then(|m| fight.unit(m.unit).cast_bar(fight.time()))
            .filter(|(ab, ..)| ab.id == "tolling_bell")
            .map_or(0.12, |(_, _, elapsed, duration)| {
                let t = (elapsed / duration.max(0.01)).clamp(0., 1.);
                0.45 + 3.8 * t * t
            });
        world.set_glow_channel(stone::library::TOLL, toll, None)?;
        for part in &mut self.parts {
            part.sync(world, host)?;
        }
        let open = host.mechanism_open(access::DOOR);
        if open != self.open {
            world.set_opening_open(self.high, open)?;
            self.open = open;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn host_rules() -> &'static solvane_rules::Rules {
        static RULES: std::sync::OnceLock<solvane_rules::Rules> = std::sync::OnceLock::new();
        RULES.get_or_init(|| {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
            solvane_rules::Rules::load(path).unwrap()
        })
    }

    #[test]
    fn one_gate_body_moves_above_full_headroom() {
        let feet = Vec3::new(1., 6., 20.);
        for p in [access::FRONT, access::LOW, access::HIGH] {
            let [closed, open] = p.poses(feet);
            assert!((closed.position - Vec3::Y * (p.height * 0.5) - feet - p.at).length() < 0.001);
            assert!(open.position.y - closed.position.y > p.height);
            assert_eq!(open.position.x, closed.position.x);
            assert_eq!(open.position.z, closed.position.z);
        }
        assert!(LEVER.z > ENTRY.z + PASSAGE);
        // The procedural dressing cannot install its own colliders or gate state.
        let builder = include_str!("keep/stone.rs");
        for primitive in ["world.", "install_mechanism(", "add_collider_box("] {
            assert!(!builder.contains(primitive));
        }
    }

    #[test]
    #[ignore = "slow: builds Veridia, the masonry, visibility and walk maps"]
    fn fen_road_postern_and_portcullis_share_the_real_ground() {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let land =
            crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap();
        let land = std::sync::Arc::new(land);
        let plan = Plan::prepare(&land).unwrap();
        let at = plan.at;
        let towns = crate::towns::MapTowns::new(land.clone());
        let encounters =
            crate::encounters::EncountersFile::load(&data.join("encounters.json")).unwrap();
        let mut checked = 0;
        for camp in &encounters.maps[SITE].camps {
            for m in &camp.mobs {
                let x = camp.at[0] + m.at[0];
                let z = camp.at[1] + m.at[1];
                if z > at.z + 18.65 {
                    let home = towns.camp_floor(x, z, camp.y).unwrap();
                    let expected = if z >= at.z + 55. { 4.54 } else { 0.04 };
                    assert!(
                        (home - at.y - expected).abs() < 0.002,
                        "{}: {home}",
                        m.creature
                    );
                    let toes = Vec3::new(x, home, z);
                    assert!(
                        !plan
                            .rules
                            .cover
                            .blocks(toes + Vec3::Y * 0.25, toes + Vec3::Y * 1.9),
                        "{} in solid",
                        m.creature
                    );
                    assert_eq!(home, towns.body_y([x, home, z], 1.7));
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 7, "the banquet and library camps");
        // A point sample alone cannot tell if a companion's leading edge
        // collides with a higher tread. Exercise the live body mover both ways.
        let mut physics = World::new();
        for &(place, half) in &plan.solids {
            physics.add_collider_box(place, half).unwrap();
        }
        for x in [-7.5, 7.5] {
            for stride in [0.05, 0.12, 0.20] {
                for dir in [1., -1.] {
                    let bottom = at + Vec3::new(x, 0.04, 44.);
                    let top = at + Vec3::new(x, 4.54, 56.);
                    let (mut feet, end) = if dir > 0. {
                        (bottom, top)
                    } else {
                        (top, bottom)
                    };
                    for _ in 0..300 {
                        if (end.z - feet.z) * dir <= 0. {
                            break;
                        }
                        let (mut next, _) = crate::land::walk_body(
                            &physics,
                            feet,
                            [0., 0., dir * 4.],
                            stride / 4.,
                            crate::land::BODY_RADIUS_M,
                        );
                        next.y = towns.body_y([next.x, feet.y, next.z], 1.7);
                        assert!((next.y - feet.y).abs() <= 0.65);
                        feet = next;
                    }
                    assert!(
                        feet.distance(end) < 0.25,
                        "stride {stride} from {x} toward {dir}, stopped at {:?}",
                        feet - at
                    );
                }
            }
        }
        let eyes = |x, z| at + Vec3::new(x, 1.55, z);
        let cover = &plan.rules.cover;
        assert_eq!(plan.openings.len(), 2);
        assert_eq!(plan.stair_doors.len(), 2);
        assert!(cover.blocks(eyes(6., -14.), eyes(6., 0.)));
        assert!(!cover.blocks(eyes(0., -14.), eyes(0., 0.)));
        assert!(!cover.blocks(eyes(-12., -14.), eyes(-12., 0.)));
        assert!(cover.blocks(eyes(0., -7.), at + Vec3::new(0., 9., -7.)));
        assert!(!cover.blocks(eyes(0., 0.), at + Vec3::Y * 9.));
        // The piers beside the feast table must actually break Malrik's cast.
        assert!(cover.blocks(eyes(0., 37.), eyes(-4.2, 27.)));
        assert!(!cover.blocks(eyes(0., 37.), eyes(-4.2, 33.)));
        let mut host = Host::new(host_rules(), crate::host::OpenGround, "Keep", vec![]);
        plan.rules.install(&mut host).unwrap();
        let site = Site(at);
        let mut start = Vec2::new(0., -23.);
        let mut y = land.height(at.x, at.z - 23.);
        let who = host.join("Ada", [at.x, y, at.z - 23.], 0.);
        // The clapper should be visible before committing to the climb.
        assert!(!cover.blocks(eyes(0., 43.), at + stone::library::MOUTH));
        let high = |x, z| at + Vec3::new(x, 6.04, z);
        assert!(cover.blocks(high(0., 60.), high(6., 58.5)));
        assert!(!cover.blocks(high(0., 60.), high(0., 56.6)));
        for (goal, fixture) in access::procession(true) {
            let end = Vec2::from(goal);
            let steps = (start.distance(end) / 0.15).ceil() as usize;
            for step in 1..=steps {
                let q = start.lerp(end, step as f32 / steps as f32);
                let (x, z) = (at.x + q.x, at.z + q.y);
                let ground = land.height(x, z);
                let floor = site.stair_floor([x, y, z]).unwrap_or(ground);
                assert!(
                    (floor - y).abs() < 0.31,
                    "step at {q:?} from {y} to {floor}"
                );
                assert!(ground < floor + 0.12, "terrain above paving at {q:?}");
                assert!(land.water_level(x, z).is_none_or(|h| h < floor));
                y = floor;
                let feet = Vec3::new(x, y, z);
                assert!(
                    !cover.blocks(feet + Vec3::Y * 0.32, feet + Vec3::Y * 1.90),
                    "blocked at {q:?} y={}",
                    y - at.y
                );
            }
            if let Some(id) = fixture {
                host.put_player(who, [at.x + end.x, y, at.z + end.y], 0.);
                assert_eq!(host.near_mechanism(who), Some(id), "at {end:?}");
                host.apply_intent(who, crate::intent::Intent::Interact(id.into()));
                assert!(host.mechanism_open(id), "could not open {id}");
            }
            start = end;
        }
        // Companions must ascend a flight instead of walking into the shelf wall.
        let route = cover
            .test_path(eyes(0., 43.), high(0., 60.))
            .expect("belfry walk");
        assert!(
            route.iter().any(|q| (q[0] - at.x).abs() > 5.7),
            "no stair in {route:?}"
        );
        let below = &plan.rules.below;
        let origin = at + vault::AT;
        let eye = |x, z| origin + Vec3::new(x, 1.5, z);
        for sx in [-1., 1.] {
            for sz in [-1., 1.] {
                assert!(below.blocks(eye(0., -37.), eye(5.7 * sx, -37. + 6. * sz)));
            }
        }
        assert!(!below.blocks(eye(0., -25.), eye(0., -43.)));
        assert!(below.test_path(eye(10., -13.), eye(29., -11.6)).is_some());
        let w = land.dungeons.iter().find(|w| w.id() == crypt::ID).unwrap();
        let camp = &encounters.maps[SITE].camps;
        assert_eq!(camp.len(), 8);
        for m in &camp.last().unwrap().mobs {
            let c = camp.last().unwrap();
            let x = c.at[0] + m.at[0];
            let z = c.at[1] + m.at[1];
            let home = towns.camp_floor(x, z, c.y).unwrap();
            assert!(
                (home - origin.y).abs() < 0.01,
                "{} off slab {home}",
                m.creature
            );
            assert!(
                !below.blocks(Vec3::new(x, home + 0.25, z), Vec3::new(x, home + 2., z)),
                "{} in stone",
                m.creature
            );
        }
        let mut prev = origin;
        let mut checked = 0;
        for (goal, fixture) in access::vault_procession() {
            if goal[1] > crypt::CELL {
                continue;
            }
            let end = at + Vec3::new(goal[0], crypt::DEPTH, goal[1]);
            let n = (prev.distance(end) / 0.15).ceil() as usize;
            for k in 1..=n {
                let p = prev.lerp(end, k as f32 / n as f32);
                assert!(
                    !below.blocks(p + Vec3::Y * 0.28, p + Vec3::Y * 2.15),
                    "solid at {:?}",
                    p - origin
                );
                for h in [0.35, 1.5, 2.4] {
                    let q = p + Vec3::Y * h;
                    assert!(
                        w.carve(q.to_array(), land.height(p.x, p.z) - q.y) < 0.,
                        "rock at {:?}",
                        q - origin
                    );
                }
                let y = towns.restore_floor(p.to_array());
                assert!(
                    (y - origin.y).abs() < 0.28,
                    "floor at {:?} is {y}",
                    p - origin
                );
            }
            if let Some(id) = fixture {
                host.put_player(who, end.to_array(), 0.);
                if id == vault::CACHE {
                    assert!(host.near_mechanism(who).is_none());
                    for _ in 0..solvane_rules::sluice::END {
                        host.tick();
                    }
                    assert!(host.sluice().revealed());
                }
                assert_eq!(host.near_mechanism(who), Some(id));
                host.apply_intent(who, crate::intent::Intent::Interact(id.into()));
                assert!(
                    if id == vault::RELEASE {
                        host.sluice().active()
                    } else {
                        host.mechanism_open(id)
                    },
                    "{id}"
                );
                checked += 1;
            }
            prev = end;
        }
        assert_eq!(checked, 4);
        let data_file = crate::wonders::WondersFile::load(&data).unwrap();
        let prepared = crate::wonders::prepare(&data_file, &land.dungeons)
            .unwrap()
            .with_built_site(&data_file, &plan.rules)
            .unwrap();
        for (id, eye) in [
            ("duskhollow_last_toast", eyes(2., 35.6)),
            ("duskhollow_unbound", eyes(0., 52.8)),
        ] {
            let site = prepared.sites.iter().find(|s| s.id == id).unwrap();
            assert!(
                eye.distance(site.centre) < site.found_m && !cover.blocks(eye, site.centre),
                "{id} hidden"
            );
        }
        let route = [
            (0., -23.),
            (0., -15.),
            (-12., -15.),
            (-12., 0.),
            (0., 0.),
            (3., -3.1),
            (0., -3.1),
            (0., -15.),
        ];
        for pair in route.windows(2) {
            let a = eyes(pair[0].0, pair[0].1);
            let b = eyes(pair[1].0, pair[1].1);
            for i in 0..=50 {
                let p = a.lerp(b, i as f32 / 50.);
                let y = land.height(p.x, p.z);
                assert!((y - at.y).abs() < 0.35, "floor mismatch {p:?} at {y}");
                assert!(land.water_level(p.x, p.z).is_none_or(|h| h < y));
                assert!(
                    !cover.blocks(p - Vec3::Y * 1.1, p + Vec3::Y * 0.4),
                    "blocked at {p:?}"
                );
            }
        }
    }
}
