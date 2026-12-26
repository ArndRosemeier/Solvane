//! Every creature through a minute of the worst a fight can do to its
//! animation: struck while it bites, called off a cast into a run, dead and
//! up again, always before the last move is over. No bone may be somewhere
//! else from one frame to the next ([`engine::jitter`]).
use super::*;
use engine::jitter::{JitterCheck, Line};
use engine::rng::SplitMix64;

const DT: f32 = 1.0 / 60.0;
/// Small jumps left in an hour and a half of unrest (a paw, an ear or a tail,
/// for a frame, when a blow is broken off for a run; 3,722 before Engine
/// carried each joint's motion over). Lower it when one goes, never raise it.
/// Four came in when the lion and the boars were first read as standing on
/// four legs: a foreleg at full run, a snout in the boar's own attack.
const LEFT: u32 = 58;
/// The same on a hillside. Without feet that look for the ground it is 69.
const LEFT_ON_A_SLOPE: u32 = 75;

/// What happens to a body next.
fn upset(world: &mut World, e: EntityId, cm: &CreatureModel, look: &crate::encounters::ModelLook, rng: &mut SplitMix64, does: &mut Does) -> EngineResult<()> {
    let one_in = |rng: &mut SplitMix64, n: u64| rng.next_u64() % n == 0;
    if one_in(rng, 2) {
        world.anim_trigger(e, if look.casting.is_some() && one_in(rng, 3) { "release" } else { "attack" })?;
    }
    if one_in(rng, 2) {
        does.speed = [0.0, 0.0, cm.walk_mps, cm.run_mps][(one_in(rng, 2) as usize) * 2 + one_in(rng, 2) as usize];
    }
    if one_in(rng, 2) {
        does.fighting = !does.fighting;
    }
    does.casting = one_in(rng, 4);
    does.aloft = one_in(rng, 6);
    does.dead = one_in(rng, 9);
    does.turning = [0.0, 0.0, 180.0, -120.0][(one_in(rng, 2) as usize) * 2 + one_in(rng, 2) as usize];
    if one_in(rng, 2) {
        let side = (rng.next_u64() % 360) as f32;
        let out = Vec3::new(side.to_radians().sin(), 0.0, side.to_radians().cos());
        let at = world.world_transform(e)?.w_axis.truncate();
        world.strike(e, at + (out * 0.2 + Vec3::Y * 0.7) * cm.height_m, -out, 1.2)?;
    }
    Ok(())
}

#[derive(Default)]
struct Does {
    speed: f32,
    turning: f32,
    fighting: bool,
    casting: bool,
    aloft: bool,
    dead: bool,
}

/// A man whose face the creature follows, as in a fight: he walks round it,
/// close by and right under its head, and now and then it has nobody.
#[derive(Default)]
struct Foe {
    /// Where he is and where he walks to, from the creature's feet.
    off: Vec3,
    to: Vec3,
    seen: bool,
}

impl Foe {
    fn walk(&mut self, world: &mut World, e: EntityId, at: Vec3, tall_m: f32, rng: &mut SplitMix64, dt: f32) -> EngineResult<()> {
        let left = self.to - self.off;
        if left.length() < 0.1 {
            let (side, far) = ((rng.next_u64() % 360) as f32, (rng.next_u64() % 100) as f32 * 0.01);
            let side = side.to_radians();
            self.to = Vec3::new(side.sin(), 0.0, side.cos()) * (0.3 + far * tall_m.max(1.8) * 1.5);
            self.seen = rng.next_u64() % 5 != 0;
        }
        self.off += left.clamp_length_max(5.0 * dt);
        let face = at + self.off + Vec3::Y * 1.6;
        // A body with no head to turn refuses, as it does in the game.
        let _ = world.set_look_at(e, self.seen.then(|| LookAt::at(face).response(5.0)));
        Ok(())
    }
}

/// A hillside: how much it rises over a metre of x and of z.
type Slope = [f32; 2];
const LEVEL: Slope = [0.0, 0.0];
const HILLSIDE: Slope = [0.3, -0.18];

/// How high the hillside is, well over the level ground every world has.
fn hill(slope: Slope, x: f32, z: f32) -> f32 {
    if slope == LEVEL { 0.0 } else { 90.0 + slope[0] * x + slope[1] * z }
}

/// `seconds` of unrest for one creature; what jumped.
fn unrest(models: &CreatureModels, id: &str, seconds: f32, slope: Slope) -> EngineResult<Vec<Line>> {
    let (cm, look) = (&models.models[id], &models.looks.models[id]);
    let mut world = World::new();
    if slope != LEVEL {
        let mut side = Mesh::new();
        let far = 200.0;
        let [a, b, c, d] = [(-far, -far), (-far, far), (far, far), (far, -far)].map(|(x, z)| side.add_point((x, hill(slope, x, z), z)));
        side.add_quad(a?, b?, c?, d?)?;
        world.spawn(side);
    }
    let born = |world: &mut World, check: &mut JitterCheck| -> EngineResult<EntityId> {
        let e = world.spawn_animated_shared(cm.model.clone(), Place::new(0.0, hill(slope, 0.0, 0.0), 0.0).with_scale(cm.scale))?;
        world.set_anim_graph(e, models.graph(id))?;
        check.name(e, id);
        Ok(e)
    };
    let mut check = JitterCheck::new(None);
    let mut e = born(&mut world, &mut check)?;
    let mut rng = SplitMix64::new(engine::rng::name_hash(0, id));
    let (mut does, mut next_s, mut meant, mut at) = (Does::default(), 1.0, 0.0f32, Vec3::ZERO);
    let mut heading = heading::Heading::new(0.0).tall(cm.height_m);
    let mut foe = Foe::default();
    for i in 0..(seconds / DT) as usize {
        let t = i as f32 * DT;
        if t >= next_s {
            next_s = t + 0.15 + (rng.next_u64() % 1000) as f32 * 0.0012;
            let was_dead = does.dead;
            upset(&mut world, e, cm, look, &mut rng, &mut does)?;
            if was_dead && !does.dead {
                // The dead do not get up: another comes in its place.
                world.despawn(e);
                e = born(&mut world, &mut check)?;
            }
        }
        meant += does.turning * DT;
        let yaw = heading.turn(meant, DT);
        at = Vec3::from(engine::flat::ahead(at.to_array(), yaw, does.speed * DT));
        at.y = hill(slope, at.x, at.z);
        world.set_place(e, Place::new(at.x, at.y, at.z).with_yaw_deg(yaw).with_scale(cm.scale))?;
        // Feet look for the ground only near the camera.
        world.look_first_person(at + Vec3::Y * 2.0, 0.0, 0.0);
        world.set_anim_value(e, "speed", does.speed / cm.scale)?;
        world.set_anim_flag(e, "dead", does.dead)?;
        let doing = moves::Doing { casting: does.casting, aloft: does.aloft, fighting: does.fighting };
        models.show_doing(&mut world, e, id, doing)?;
        foe.walk(&mut world, e, at, cm.height_m, &mut rng, DT)?;
        world.tick_animations(DT);
        check.look(&world, DT);
    }
    Ok(check.report())
}

#[test]
#[ignore = "slow: a minute of fighting for every creature model"]
fn no_bone_of_any_creature_teleports() {
    calm("on level ground", LEVEL, LEFT);
}

/// The same on a hillside, where feet and bodies follow the ground.
#[test]
#[ignore = "slow: a minute of fighting for every creature model"]
fn no_bone_of_any_creature_teleports_on_a_slope() {
    calm("on a slope", HILLSIDE, LEFT_ON_A_SLOPE);
}

fn calm(place: &str, slope: Slope, left: u32) {
    let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
    let (dir, licensed) = (solvane_base::repo::game().join("assets/creatures"), solvane_base::repo::assets());
    let only = engine::env::text("CREATURE");
    // Looks that share a file and clips differ in tint and size only.
    let mut files = std::collections::BTreeMap::new();
    for (id, l) in looks.models.iter().filter(|(id, _)| only.as_ref().is_none_or(|o| id.contains(o.as_str()))) {
        files.entry((l.path(id, &dir, &licensed), format!("{:?}{:?}{:?}", l.clips, l.casting, l.aloft))).or_insert(id.clone());
    }
    let ids: Vec<String> = files.into_values().collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let wrong = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
            s.spawn(|| {
                while let Some(id) = ids.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let one = CreatureModels::load_one(&dir, &licensed, &looks, id).unwrap();
                    let models = CreatureModels { models: BTreeMap::from([(id.clone(), one)]), looks: looks.clone() };
                    let found = unrest(&models, id, 60.0, slope).unwrap();
                    wrong.lock().unwrap().extend(found.iter().map(|l| (l.find.times, l.to_string())));
                }
            });
        }
    });
    let mut wrong: Vec<(u32, String)> = wrong.into_inner().unwrap();
    wrong.sort_by(|a, b| b.cmp(a));
    let times: u32 = wrong.iter().map(|w| w.0).sum();
    let list = wrong.into_iter().map(|w| w.1).collect::<Vec<_>>().join("\n");
    println!("{} creatures {place}, {times} jumps:\n{list}", ids.len());
    assert!(times <= left || only.is_some(), "{times} jumps {place}, {left} before:\n{list}");
}
