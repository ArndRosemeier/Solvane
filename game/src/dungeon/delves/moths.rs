//! What a web of the open land looks like (docs/overland/traps.md): fine threads between two
//! saplings, and some steps before it a pale dead stump with white moths on its bark. When somebody
//! comes near they fly up, swarm to the web, and their dust falls on it: now everybody sees it. After
//! a while they come back to where they sat. When, the host says (`host_traps.rs`): the moths are a
//! fixture, open while they are in the air.
use super::traps::{on_ground, Slope};
use crate::dungeon::landmarks::briar::parts::leaf;
use crate::dungeon::landmarks::forms::{dimmed, root};
use crate::dungeon::landmarks::{silk, threads};
use crate::dungeon::weather;
use crate::host::traps::moths_of;
use crate::host::Host;
use engine::prelude::*;
use engine::rng::smoothstep;
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::{WEB_HALF_M, WEB_UP_M};
use solvane_areas::life::traps::Hidden;
use solvane_areas::noise::Rng;
use std::f32::consts::TAU;

const STUMP: &str = "pockets/prop_moth_stump.glb";
const MOTHS: usize = 32;
/// From the body to the tip of a wing (m): these are large moths.
const WING_M: f32 = 0.075;
/// How thick a thread is, and one with dust on it (m, half).
const FINE_M: f32 = 0.0014;
const DUSTY_M: f32 = 0.0045;
/// Each sapling stands so far from the middle (m).
const POST_M: f32 = WEB_HALF_M * 1.14;
/// They need so long to rise and to settle again (s).
const RISE_S: f32 = 2.6;
const SETTLE_S: f32 = 5.;
/// The dust falls and is gone again in this time (s).
const DUST_S: f32 = 2.4;
/// Beyond this nobody sees one of them move (m).
const TENDED_M: f32 = 70.;

/// Dust on the threads: `params[0].x` of it.
const DUST: &str = r#"
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let lies = clamp(m.params[0].x * 1.6 - 0.6 * fract(sin(dot(floor(m.object_pos * 9.0), vec3<f32>(12.99, 78.23, 37.72))) * 43758.5), 0.0, 1.0);
    o.color = vec4<f32>(base.color.rgb, lies);
    o.emission = base.color.rgb * 0.16 * lies;
    return o;
}
"#;

/// The threads of a web in its own frame, across the way.
pub(super) fn net(look: u32, thick: f32) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    // The same threads, whatever is on them.
    let mut rng = Rng::new(0x3EB0 + u64::from(look));
    threads(&mut m, Vec3::Y * WEB_UP_M, [Vec3::X * WEB_HALF_M, Vec3::Y * 0.98], 0.99, 0.12, thick, &mut rng)?;
    // What it hangs by.
    for (a, y) in [(0.6, 2.3), (0.05, 1.3), (-0.6, 0.12), (1.15, 2.42), (-1.1, 0.04)] {
        for side in [-1., 1.] {
            let on = Vec3::new(side * f32::cos(a) * WEB_HALF_M * 0.84, WEB_UP_M + f32::sin(a) * 0.82, 0.);
            let post = Vec3::new(side * POST_M, y + rng.range([-0.08, 0.08]), 0.);
            root(&mut m, [(on, thick), (on.lerp(post, 0.5) - Vec3::Y * 0.015, thick), (post, thick * 1.3)], 0., silk())?;
        }
    }
    Ok(m)
}

/// The two saplings it hangs between: slender, and drawn towards each other by the threads.
pub(super) fn posts(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut leaves = Mesh::new();
    let bark = rgb(206, 190, 168);
    for side in [-1., 1.] {
        let tall = rng.range([2.9, 3.7]);
        let aside = rng.range([-0.3, 0.3]);
        // Upright as far as the web reaches, then its top nods over.
        let up = |t: f32| {
            let nods = (t - 0.55).max(0.) * 1.5;
            let y = -0.25 + (tall + 0.25) * (t - nods * nods * 0.22);
            Vec3::new(side * (POST_M - 0.75 * nods * nods) + 0.025 * (t * 11.).sin(), y, aside * nods + 0.03 * (t * 7.).cos())
        };
        let stem: [(Vec3, f32); 9] = std::array::from_fn(|i| {
            let t = i as f32 / 8.;
            (up(t), 0.042 * (1. - t).powf(0.7) + 0.004)
        });
        root(&mut m, stem, 0.3, bark)?;
        for i in 0..19 {
            let t = 0.2 + 0.042 * i as f32;
            let a = i as f32 * 2.4 + rng.range([-0.4, 0.4]);
            // Few of them stand into the web.
            let way = Vec3::new(a.sin() * 0.7 + side * 0.55, rng.range([0.15, 0.6]), a.cos()).normalize();
            let from = up(t);
            let long = rng.range([0.4, 0.75]) * (1.3 - t);
            let droop = |k: f32| from + way * long * k - Vec3::Y * long * 0.3 * k * k;
            root(&mut m, [(from, 0.011), (droop(0.5), 0.007), (droop(1.), 0.003)], 0.2, bark)?;
            for k in 0..16 {
                let p = droop(0.2 + 0.8 * k as f32 / 15.);
                let b = rng.range([0., TAU]);
                let out = Vec3::new(b.sin(), rng.range([-0.6, 0.15]), b.cos()).normalize();
                let green = dimmed(rgb(142, 164, 88), rng.range([0.6, 1.]));
                leaf(&mut leaves, p, out, [rng.range([0.09, 0.15]), rng.range([0.05, 0.085])], green)?;
            }
        }
    }
    weather::wood().apply_scaled(&mut m, 0.4)?;
    m.append_translated(&leaves, Vec3::ZERO)?;
    Ok(m)
}

/// A moth with open wings on the plane y = 0, its head to +Z.
fn moth() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let (white, dusk) = (rgb(244, 242, 232), rgb(196, 188, 170));
    for side in [-1., 1.] {
        let p = |x: f32, z: f32| Vec3::new(side * x * WING_M, x * WING_M * 0.22 + 0.003, z * WING_M);
        // The fore wing, and the rounder one behind it.
        for (outline, c) in [([p(0.05, 0.12), p(0.7, 0.62), p(1., 0.42), p(0.72, -0.05)], white), ([p(0.05, 0.05), p(0.74, -0.02), p(0.66, -0.55), p(0.2, -0.62)], dimmed(white, 0.9))] {
            for up in [true, false] {
                let ids = outline.iter().enumerate().map(|(i, q)| {
                    let id = m.add_point(*q)?;
                    m.set_point_color(id, if i == 0 { dusk } else { c })?;
                    Ok::<_, EngineError>(id)
                });
                let [a, b, c, d] = ids.collect::<EngineResult<Vec<_>>>()?.try_into().expect("four");
                if up == (side < 0.) { m.add_quad(a, b, c, d)? } else { m.add_quad(d, c, b, a)? }
            }
        }
    }
    root(&mut m, [(Vec3::new(0., 0.004, -0.034), 0.003), (Vec3::new(0., 0.006, 0.), 0.0075), (Vec3::new(0., 0.005, 0.022), 0.005)], 0., dusk)?;
    Ok(m)
}

/// Where a moth sits, and how it is turned there.
#[derive(Clone, Copy, Debug, engine_shelf::Keep)]
struct Perch {
    at: Vec3,
    turn: Quat,
}

/// Spots on the bark of `stump` that look up or out, at `base`.
fn perches(stump: &[Mesh], base: Place, rng: &mut Rng) -> EngineResult<Vec<Perch>> {
    let m = base.to_matrix();
    let (mut tris, mut all) = (vec![], 0.);
    for mesh in stump {
        let b = mesh.build();
        for t in b.indices.chunks_exact(3) {
            let [p, q, r] = [t[0], t[1], t[2]].map(|i| m.transform_point3(b.positions[i as usize]));
            let cross = (q - p).cross(r - p);
            let n = cross.normalize_or_zero();
            if n.y > -0.2 && n != Vec3::ZERO && (p.y + q.y + r.y) / 3. > base.position.y + 0.25 {
                all += cross.length();
                tris.push((all, [p, q, r], n));
            }
        }
    }
    if tris.is_empty() {
        return Err(EngineError::InvalidValue(format!("{STUMP}: no bark for a moth to sit on")));
    }
    Ok((0..MOTHS)
        .map(|_| {
            let pick = rng.range([0., all]);
            let (_, [p, q, r], n) = tris[tris.partition_point(|t| t.0 < pick).min(tris.len() - 1)];
            let (mut u, mut v) = (rng.f32(), rng.f32());
            if u + v > 1. {
                (u, v) = (1. - u, 1. - v);
            }
            let spin = Quat::from_rotation_y(rng.range([0., TAU]));
            Perch { at: p + (q - p) * u + (r - p) * v + n * 0.006, turn: Quat::from_rotation_arc(Vec3::Y, n) * spin }
        })
        .collect())
}

/// One web and its moths, made on the land worker. (The stump and the saplings join the scenery.)
#[derive(engine_shelf::Keep)]
pub(super) struct Roost {
    id: String,
    /// The foot of the web.
    web: Place,
    dust: PreparedMesh,
    perches: Vec<Perch>,
}

/// The stump's meshes, which all webs share.
pub(super) fn stump() -> EngineResult<Vec<Mesh>> {
    let props = crate::pockets::props_dir();
    crate::pockets::scene_prop_meshes(&props.join(STUMP), &props, STUMP)
}

impl Roost {
    /// `web`: how it stands on the ground. Gives back where the stump stands.
    pub fn make(h: &Hidden, c: &Continent, web: Place, stump: &[Mesh], dust: PreparedMesh) -> EngineResult<(Self, Place)> {
        let [x, z] = h.moths.ok_or_else(|| EngineError::InvalidValue(format!("{}: a web without moths", h.id)))?;
        let mut rng = Rng::new(u64::from(h.seed) ^ 0x30735);
        let upright = Place::new(x, c.drawn_height(x, z) - 0.04, z).with_yaw_deg(rng.range([0., 360.]));
        let foot = on_ground(upright, Place::new(0., 0., 0.), Slope(Slope::at(c, [x, z], 0.8).0 * 0.5));
        Ok((Self { id: h.id.clone(), web, dust, perches: perches(stump, foot, &mut rng)? }, foot))
    }
}

struct LiveRoost {
    id: String,
    moths: String,
    web: Place,
    /// Over the stump, and before the web: they swarm between the two.
    round: [Vec3; 2],
    perches: Vec<Perch>,
    dust: EntityId,
    /// How far they are up, and how much of the dust lies, 0 to 1.
    up: f32,
    lies: f32,
    /// What was shown last.
    told: Option<(bool, f32)>,
}

/// All webs' moths in the world.
pub(super) struct Roosts {
    all: Vec<LiveRoost>,
    /// One swarm and one coat of dust: webs lie so far apart that one sees one at a time.
    moths: Vec<EntityId>,
    dust: Option<CustomMaterialId>,
}

/// Where moth `i` is: `up` from 0 on its perch to 1 in the swarm.
fn flies(i: usize, perch: Perch, round: [Vec3; 2], up: f32, clock_s: f32) -> Place {
    let k = i as f32;
    let own = |a: f32| (k * a).fract();
    // Not all at once.
    let e = smoothstep(0., 1., up * 1.7 - 0.7 * own(0.618));
    let sits = Place::new(perch.at.x, perch.at.y, perch.at.z).with_rotation(perch.turn);
    if e <= 0. {
        // A wing stirs now and then.
        let stirs = (clock_s * (0.5 + own(0.37)) + k).sin().max(0.).powi(12);
        return sits.with_stretch(Vec3::new(1. - 0.55 * stirs * (clock_s * 14.).sin().abs(), 1. + stirs, 1.));
    }
    let to = smoothstep(-0.7, 0.9, (clock_s * (0.16 + 0.1 * own(0.27)) + own(0.71) * TAU).sin());
    let mid = round[0].lerp(round[1], 0.25 + 0.75 * to);
    let (a, b) = (clock_s * (0.9 + 0.9 * own(0.43)) + own(0.53) * TAU, clock_s * (1.7 + own(0.91)) + k);
    let r = 0.45 + 1.1 * own(0.29);
    let turn = if i % 2 == 0 { 1. } else { -1. };
    let bob = 0.4 * b.sin() + 0.14 * (clock_s * 6.3 + k).sin();
    let swarm = mid + Vec3::new(a.cos() * r, bob, a.sin() * r * turn);
    let p = perch.at.lerp(swarm, e) + Vec3::Y * (e * (1. - e) * 1.6);
    let yaw = Quat::from_rotation_y((-a.sin()).atan2(a.cos() * turn));
    let bank = Quat::from_rotation_x(-0.35) * Quat::from_rotation_z(0.4 * b.cos());
    let beat = (clock_s * (34. + 9. * own(0.83)) + k).sin();
    Place::new(p.x, p.y, p.z)
        .with_rotation(perch.turn.slerp(yaw * bank, e))
        .with_stretch(Vec3::new(1. - 0.6 * e * beat.max(0.), 1. + 3.2 * e * beat, 1.))
}

impl Roosts {
    pub fn spawn(all: Vec<Roost>, world: &mut World, host: &Host) -> EngineResult<Self> {
        if all.is_empty() {
            return Ok(Self { all: vec![], moths: vec![], dust: None });
        }
        let dust = world.add_material(CustomMaterial::new("moth dust", DUST).see_through())?;
        let first = world.spawn_instanced(moth()?);
        let mut moths = vec![first];
        for _ in 1..all.len() {
            moths.push(world.spawn_instanced_like(first)?);
        }
        for &id in &moths {
            world.set_passable(id, true)?;
        }
        let all = all.into_iter().map(|r| {
            let coat = world.place_prepared(r.dust, r.web)?;
            world.set_passable(coat, true)?;
            world.set_custom_material(coat, dust)?;
            world.set_unseen(coat, true)?;
            let at = r.perches.iter().map(|p| p.at).sum::<Vec3>() / r.perches.len() as f32;
            let web = r.web.to_matrix();
            let before = web.transform_point3(Vec3::new(0., WEB_UP_M + 0.7, -0.5));
            let moths = moths_of(&r.id);
            let up = if host.mechanism_open(&moths) { 1. } else { 0. };
            Ok(LiveRoost { moths, id: r.id, web: r.web, round: [at + Vec3::Y * 1.5, before], perches: r.perches, dust: coat, up, lies: up, told: None })
        });
        Ok(Self { all: all.collect::<EngineResult<_>>()?, moths, dust: Some(dust) })
    }

    /// Once a frame. Where moths fly up just now, if some do.
    pub fn sync(&mut self, world: &mut World, host: &Host, clock_s: f32, dt: f32) -> EngineResult<Option<Vec3>> {
        let Some(dust) = self.dust else { return Ok(None) };
        let eye = world.camera().eye();
        let mut heard = None;
        for (r, &moths) in self.all.iter_mut().zip(&self.moths) {
            let near = eye.distance(r.round[0]) < TENDED_M;
            let open = host.mechanism_open(&r.moths);
            if !near {
                (r.up, r.lies) = if open { (1., 1.) } else { (0., 0.) };
                if r.told.is_some_and(|(near, _)| !near) {
                    continue;
                }
            }
            if near && open && r.up == 0. {
                heard = Some(r.round[0]);
            }
            let to = |now: f32, up: bool, s: [f32; 2]| (now + if up { dt / s[0] } else { -dt / s[1] }).clamp(0., 1.);
            r.up = to(r.up, open, [RISE_S, SETTLE_S]);
            r.lies = to(r.lies, open && r.up > 0.6 || r.lies > 0. && open, [DUST_S, DUST_S]);
            let lies = if host.mechanism_open(&r.id) { 0. } else { r.lies };
            let places: Vec<Place> = r.perches.iter().enumerate().map(|(i, p)| flies(i, *p, r.round, r.up, clock_s)).collect();
            world.set_instances(moths, &places)?;
            if r.told != Some((near, lies)) {
                r.told = Some((near, lies));
                world.set_unseen(r.dust, !near || lies <= 0.)?;
                if near {
                    world.set_material_param(dust, 0, [lies, 0., 0., 0.])?;
                }
            }
        }
        Ok(heard)
    }

    /// The web that whoever stands at `feet` can reach and that lies between their `eye` and what
    /// they click on.
    pub fn clicked(&self, eye: Vec3, point: Vec3, feet: Vec3) -> Option<&str> {
        const REACH_M: f32 = 3.;
        let hit = |r: &&LiveRoost| {
            let own = r.web.to_matrix().inverse();
            let [a, b] = [eye, point].map(|p| own.transform_point3(p));
            if r.web.position.distance(feet) > REACH_M || (a.z < 0.) == (b.z < 0.) {
                return false;
            }
            let p = a.lerp(b, a.z / (a.z - b.z));
            p.x.abs() < WEB_HALF_M && (p.y - WEB_UP_M).abs() < WEB_UP_M
        };
        self.all.iter().find(hit).map(|r| r.id.as_str())
    }
}

/// A web as it hangs, one with dust on it, and between them moths that sit and moths that fly.
pub(crate) fn show(art: &mut crate::towns::landmarks::Art, at: Place) -> EngineResult<()> {
    let stump = stump()?;
    for (i, thick) in [FINE_M, DUSTY_M].into_iter().enumerate() {
        let web = Place { position: at.position + Vec3::X * 7. * i as f32, ..at };
        let foot = Place { position: web.position + Vec3::new(1., 0., 5.), ..at };
        art.add(posts(&mut Rng::new(5 + i as u64))?, web);
        art.add(net(i as u32, thick)?, web);
        for m in &stump {
            art.add(m.clone(), foot);
        }
        let sit = perches(&stump, foot, &mut Rng::new(3))?;
        let round = [foot.position + Vec3::Y * 2.4, web.position + Vec3::Y * 1.8];
        for (k, p) in sit.into_iter().enumerate() {
            art.add(moth()?, flies(k, p, round, i as f32, 11.));
        }
    }
    Ok(())
}

pub(super) fn fine(look: u32) -> EngineResult<Mesh> {
    net(look, FINE_M)
}

pub(super) fn dusty(look: u32) -> EngineResult<Mesh> {
    net(look, DUSTY_M)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moths_sit_on_the_bark_swarm_before_the_web_and_come_back() {
        let stump = Shape::cylinder((0., 0.7, 0.), Vec3::Y, 0.3, 1.4, 16, rgb(200, 200, 200)).unwrap();
        let foot = Place::new(4., 10., -3.);
        let all = perches(&[stump], foot, &mut Rng::new(1)).unwrap();
        assert_eq!(all.len(), MOTHS);
        let round = [Vec3::new(4., 12.4, -3.), Vec3::new(4., 11.9, 6.)];
        for (i, p) in all.iter().enumerate() {
            let off = Vec3::new(p.at.x - 4., 0., p.at.z + 3.).length();
            assert!(off < 0.32 && (9.99..11.45).contains(&p.at.y), "{:?}", p.at);
            assert_eq!(flies(i, *p, round, 0., 7.).position, p.at);
            for s in 0..200 {
                let at = flies(i, *p, round, 1., s as f32 * 0.5).position;
                assert!(at.y > 10.8 && at.x > 1.9 && at.x < 6.1 && at.z > -5.1 && at.z < 8.1, "{at}");
            }
        }
    }

    #[test]
    fn dust_lies_on_the_same_threads() {
        let [a, b] = [fine(1).unwrap().build(), dusty(1).unwrap().build()];
        assert_eq!(a.positions.len(), b.positions.len());
        assert!(a.positions.iter().zip(&b.positions).all(|(p, q)| p.distance(*q) < 0.02));
        assert!(b.positions.iter().all(|p| p.x.abs() < WEB_HALF_M * 1.3 && p.y < 2.6));
    }
}
