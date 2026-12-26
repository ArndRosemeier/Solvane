//! Every creature on two legs as it stands about and on guard, in moves it
//! borrows from people: both its feet come down on the ground, and not into it.
use super::*;

/// Of its height: how far off the ground a foot may be that stands.
const STANDS: f32 = 0.02;
/// And how far into it.
const SINKS: f32 = 0.06;

/// How high over the ground each foot's lowest point is at `s` seconds of
/// `clip`, as shares of the body's height.
fn soles(m: &CreatureModel, rig: &LifeRig, clip: usize, s: f32) -> Vec<f32> {
    let model = &m.model;
    let mats = engine::anim::sample_joint_matrices(model, clip, s);
    let of = |j: usize| rig.feet().position(|f| std::iter::successors(Some(j), |&i| model.skeleton.parents[i]).any(|i| i == f));
    let on: Vec<Option<usize>> = (0..model.skeleton.parents.len()).map(of).collect();
    let mut low = vec![f32::MAX; rig.feet().count()];
    let mut tall = 0.0f32;
    for k in &model.meshes {
        for ((p, js), ws) in k.positions.iter().zip(&k.joints).zip(&k.weights) {
            tall = tall.max(p.y);
            let most = (0..4).max_by(|&a, &b| ws[a].total_cmp(&ws[b])).unwrap_or(0);
            let Some(foot) = on[js[most] as usize] else { continue };
            let at: Vec3 = (0..4).map(|i| mats[js[i] as usize].transform_point3(*p) * ws[i]).sum();
            low[foot] = low[foot].min(at.y);
        }
    }
    low.iter().map(|l| l / tall).collect()
}

/// The clips it stands with in which a foot never comes down, or sinks.
fn hangs(m: &CreatureModel) -> Vec<String> {
    let Some(rig) = m.lively.as_ref().map(|l| &l.rig).filter(|r| r.plan() == BodyPlan::Biped) else { return Vec::new() };
    let stands = [Some(&m.clips.idle), m.stands.guard.as_ref()].into_iter().flatten();
    let mut said = Vec::new();
    for name in stands.chain(&m.stands.fidgets).chain(&m.stands.taunts) {
        let k = m.model.clips.iter().position(|c| &c.name == name).unwrap();
        let long = m.model.clips[k].duration;
        let at: Vec<Vec<f32>> = (0..24).map(|i| soles(m, rig, k, long * i as f32 / 24.0)).collect();
        for f in 0..rig.feet().count() {
            let h: Vec<f32> = at.iter().map(|a| a[f]).collect();
            let low = h.iter().copied().fold(f32::MAX, f32::min);
            if !(-SINKS..STANDS).contains(&low) {
                said.push(format!("in {name:?} foot {f} comes down to {low:+.3} of its height"));
            }
        }
    }
    said
}

#[test]
#[ignore = "slow: loads every creature model"]
fn every_creature_stands_on_its_feet() {
    let looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
    let (dir, licensed) = (solvane_base::repo::game().join("assets/creatures"), solvane_base::repo::assets());
    let only = engine::env::text("CREATURE");
    let mut files = std::collections::BTreeMap::new();
    for (id, l) in looks.models.iter().filter(|(id, _)| only.as_ref().is_none_or(|o| id.contains(o.as_str()))) {
        files.entry(l.path(id, &dir, &licensed)).or_insert(id.clone());
    }
    let ids: Vec<String> = files.into_values().collect();
    let (next, wrong) = (std::sync::atomic::AtomicUsize::new(0), std::sync::Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
            s.spawn(|| {
                while let Some(id) = ids.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let m = CreatureModels::load_one(&dir, &licensed, &looks, id).unwrap();
                    wrong.lock().unwrap().extend(hangs(&m).into_iter().map(|h| format!("{id}: {h}")));
                }
            });
        }
    });
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
