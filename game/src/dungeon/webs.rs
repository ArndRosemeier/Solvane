//! Corner pins measured in the GLBs' local space. The web and its rock
//! shoulders are one placement. Reject the whole web if any foot lacks
//! ground or would block a passage.
use super::{hollow::in_route, Dress, PropLook, Warren};
use engine::prelude::*;
use std::collections::BTreeMap;

struct Pin {
    at: Vec3,
    radius: f32,
}

const fn pin(x: f32, y: f32, z: f32, radius: f32) -> Pin {
    Pin {
        at: Vec3::new(x, y, z),
        radius,
    }
}

fn pins(prop: &str) -> &'static [Pin] {
    const SPAN: [Pin; 2] = [pin(-1.46, 2.19, -0.08, 0.44), pin(1.46, 2.09, 0.07, 0.42)];
    // Both lips and the neck of the funnel need backing.
    const FUNNEL: [Pin; 3] = [
        pin(-1.19, 1.38, 0.83, 0.42),
        pin(1.19, 1.35, 0.81, 0.36),
        pin(0.29, 0.87, -0.88, 0.56),
    ];
    match prop {
        "spider_web_span" => &SPAN,
        "spider_web_funnel" => &FUNNEL,
        _ => &[],
    }
}

#[derive(Clone)]
struct Stone {
    mesh: PreparedMesh,
    foot: f32,
    height: f32,
}

impl Stone {
    fn new(shape: RockShape, seed: u32) -> EngineResult<Self> {
        let model = rock_model(shape, seed)?;
        Ok(Self {
            mesh: model.near.prepare(),
            foot: model.foot,
            height: model.height,
        })
    }
}

#[derive(Clone)]
pub(super) struct Rocks([Stone; 3]);

impl Rocks {
    pub(super) fn prepare(
        d: &super::Dressing,
        cache: &mut Option<Self>,
    ) -> EngineResult<Option<Self>> {
        if d.props.keys().all(|name| pins(name).is_empty()) {
            return Ok(None);
        }
        if cache.is_none() {
            *cache = Some(Self([
                Stone::new(RockShape::Spire, 32)?,
                Stone::new(RockShape::Spire, 14)?,
                Stone::new(RockShape::Boulder, 51)?,
            ]));
        }
        Ok(cache.clone())
    }
}

#[derive(engine_shelf::Keep)]
struct Support {
    foot: Vec3,
    radius: f32,
    height: f32,
    yaw: f32,
}

fn supports(
    prop: &str,
    web: Place,
    mut floor: impl FnMut(Vec3) -> Option<f32>,
) -> Option<Vec<Support>> {
    let pose = web.to_matrix();
    pins(prop)
        .iter()
        .enumerate()
        .map(|(i, pin)| {
            let at = pose.transform_point3(pin.at);
            let y = floor(at)?;
            let rise = at.y - y;
            if !(0.18..=3.0).contains(&(rise / web.scale)) {
                return None;
            }
            let radius = pin.radius * web.scale;
            let foot = at.with_y(y - radius * 0.55);
            // Keep the thread inside the shoulder, below the irregular cap.
            Some(Support {
                foot,
                radius,
                height: (at.y - foot.y) * [1.32, 1.19, 1.48][i],
                yaw: web.yaw_degrees + [19., 137., 63.][i],
            })
        })
        .collect()
}

/// Whether a chamber's web would be drawn where it is planned: the very rule
/// that places it later. True for everything that is no web.
pub(super) fn hold(w: &Warren, d: &Dress, props: &BTreeMap<String, PropLook>) -> bool {
    if pins(&d.prop).is_empty() {
        return true;
    }
    // A chamber's floor comes from the warren, never from the land.
    let land = |_: f32, _: f32| f32::NAN;
    props
        .get(&d.prop)
        .and_then(|look| d.pose(w, &land, look.scale).ok())
        .is_some_and(|web| Anchors::default().accept(w, d, web, &land))
}

// Mutate only via Anchors::accept, so partial sets never reach the world.
#[derive(Default, engine_shelf::Keep)]
pub(super) struct Anchors([Vec<Support>; 3]);

impl Anchors {
    pub(super) fn accept(
        &mut self,
        w: &Warren,
        d: &Dress,
        web: Place,
        land: &dyn Fn(f32, f32) -> f32,
    ) -> bool {
        if pins(&d.prop).is_empty() {
            return true;
        }
        let floor = |p: Vec3| {
            if d.chamber.is_some() {
                let y = w.floor_below(p.to_array(), 4.)?;
                if in_route(w, [p.x, y, p.z]) {
                    return None;
                }
                Some(y)
            } else {
                let y = land(p.x, p.z);
                // The height field can bridge a carved opening.
                (w.open([p.x, y, p.z]) < 0.05).then_some(y)
            }
        };
        let Some(set) = supports(&d.prop, web, floor) else {
            return false;
        };
        // Broken rock around the feet gives the shoulders unequal profiles.
        // Each outcrop needs its own purchase, including on a sloping approach.
        for (i, (dx, dz, proportion)) in [(-0.32, 0.14, 0.59), (0.25, -0.14, 0.41)]
            .into_iter()
            .enumerate()
        {
            let pin = pins(&d.prop)[i].at;
            let at = web
                .to_matrix()
                .transform_point3(pin + Vec3::new(dx, 0., dz));
            let base = &set[i];
            if let Some(y) = floor(at) {
                let radius = base.radius * 1.35;
                if (y - base.foot.y).abs() < radius {
                    self.0[2].push(Support {
                        foot: at.with_y(y - radius * 0.45),
                        radius,
                        height: base.height * proportion,
                        yaw: base.yaw + 87.,
                    });
                }
            }
        }
        for (batch, support) in self.0.iter_mut().zip(set) {
            batch.push(support);
        }
        true
    }

    pub(super) fn reserve(&self, clear: &mut Vec<(Vec3, f32)>) {
        clear.extend(self.0.iter().flatten().map(|s| (s.foot, s.radius + 0.3)));
    }

    pub(super) fn spawn(
        self,
        world: &mut World,
        rocks: &Rocks,
        seen: f32,
    ) -> EngineResult<()> {
        let mut solids = Vec::new();
        for (batch, stone) in self.0.into_iter().zip(&rocks.0) {
            if batch.is_empty() {
                continue;
            }
            let mut places = Vec::with_capacity(batch.len());
            for s in batch {
                let p = Place::new(s.foot.x, s.foot.y, s.foot.z)
                    .with_yaw_deg(s.yaw)
                    .with_stretch(Vec3::new(
                        s.radius / stone.foot,
                        s.height / stone.height,
                        s.radius / stone.foot,
                    ));
                solids.push(engine::rocks::rock_solid(stone.foot, stone.height, &p));
                places.push(p);
            }
            // The far shoulder must still be visible as the nearer silk fades.
            let lod = world.spawn_lod_prepared(vec![(stone.mesh.clone(), seen + 4.)])?;
            world.set_lod_places(lod, &places)?;
        }
        if !solids.is_empty() {
            world.add_solids(solids)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn web_pins_turn_with_the_mesh_and_fail_as_one() {
        let place = Place::new(17., 8., 33.).with_yaw_deg(103.).with_scale(1.17);
        for (name, n) in [("spider_web_span", 2), ("spider_web_funnel", 3)] {
            let slope = |p: Vec3| 8. + (p.z - 33.) * 0.18;
            let rocks = supports(name, place, |p| Some(slope(p))).unwrap();
            assert_eq!(rocks.len(), n);
            for (p, s) in pins(name).iter().zip(rocks) {
                let a = place.to_matrix().transform_point3(p.at);
                assert_eq!((a.x, a.z), (s.foot.x, s.foot.z));
                assert!(s.foot.y < slope(a) && s.foot.y + s.height > a.y);
            }
            let mut count = 0;
            assert!(supports(name, place, |_| {
                count += 1;
                (count < n).then_some(8.)
            })
            .is_none());
        }
    }

    #[test]
    #[ignore = "slow: checks the real carved terrain at all generated web hollows"]
    fn every_web_hollow_has_anchored_silk() {
        let data = solvane_base::repo::data();
        let land =
            crate::land::game_continent(&data, crate::land::game_area().unwrap(), 8.).unwrap();
        let mut count = 0;
        for w in land
            .dungeons
            .iter()
            .filter(|w| w.hollow().is_some_and(|h| h.theme == "web"))
        {
            count += 1;
            let dress = super::super::DungeonLooks::for_warren(&data.join("looks/dungeons"), w)
                .unwrap()
                .dressing;
            let mut rocks = Anchors::default();
            let mut hits = [0; 2];
            for d in &dress.places {
                if pins(&d.prop).is_empty() {
                    continue;
                }
                let p = d
                    .pose(w, &|x, z| land.height(x, z), dress.props[&d.prop].scale)
                    .unwrap();
                let ok = rocks.accept(w, d, p, &|x, z| land.height(x, z));
                println!(
                    "{} {:?} {} {:?} {ok}",
                    w.id(),
                    d.chamber,
                    d.prop,
                    p.position
                );
                assert!(ok, "no safe footing at {} {:?}", w.id(), d);
                hits[d.chamber.is_some() as usize] += 1;
            }
            assert!(hits[0] >= 2 && hits[1] >= 1, "{} {hits:?}", w.id());
        }
        assert!(count >= 2);
    }
}
