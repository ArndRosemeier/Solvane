//! The estate's carved stone pieces, built in AssetGenerator
//! (`prop_thornwall_*`): the garden urns on the gate piers and round the
//! fountain (one toppled), and the family plot's headstones and crosses,
//! leaning as old graves do; the dry fountain with the bronze Lady. Loaded once while loading, each with its own
//! near, middle and far model.
use super::Site;
use engine::prelude::*;
use solvane_areas::continent::thornwall::RISE;

/// The estate props under `game/assets/props/`.
const DIR: &str = "thornwall";
/// The family plot's rows (estate frame), first row nearest the court.
pub(super) const GRAVES: ([f32; 2], [f32; 2]) = ([-45., -32.], [84., 93.]);

/// Mutate only via Ornaments::prepare. Their solids join the stone's.
#[derive(engine_shelf::Keep)]
pub(super) struct Ornaments {
    kinds: Vec<(Vec<(PreparedMesh, f32)>, Vec<Place>)>,
}

/// The near, middle and far models of a prop, and how far each is drawn.
fn levels(id: &str) -> EngineResult<Vec<(PreparedMesh, f32)>> {
    let root = crate::game_root().join("assets/props");
    let file = |suffix: &str| root.join(DIR).join(format!("{id}{suffix}.glb"));
    Ok(vec![
        (
            crate::material_assets::mesh(file(""), &root)?.prepare(),
            22.,
        ),
        (
            crate::material_assets::mesh(file("_lod1"), &root)?.prepare(),
            70.,
        ),
        (
            crate::material_assets::mesh(file("_lod2"), &root)?.prepare(),
            220.,
        ),
    ])
}

/// A shared prop from another set with a single model, drawn to `reach`.
fn single(path: &str, reach: f32) -> EngineResult<Vec<(PreparedMesh, f32)>> {
    let root = crate::game_root().join("assets/props");
    Ok(vec![(
        crate::material_assets::mesh(root.join(path), &root)?.prepare(),
        reach,
    )])
}

/// The highwaymen's leavings round the stable yard, clear of their fire:
/// (prop, u, v, yaw, half size of its solid).
const YARD: [(&str, f32, f32, f32, [f32; 3]); 11] = [
    (
        "camps/prop_caravan_cart.glb",
        20.,
        42.,
        28.,
        [1.1, 1.1, 1.9],
    ),
    (
        "pockets/prop_forester_cart.glb",
        56.,
        46.,
        -62.,
        [0.6, 0.6, 1.0],
    ),
    (
        "camps/prop_supply_crates.glb",
        52.,
        15.,
        12.,
        [0.8, 0.7, 0.63],
    ),
    ("pockets/prop_crate.glb", 50.6, 14.6, 40., [0.3, 0.28, 0.28]),
    ("pockets/prop_crate.glb", 53.4, 17.1, -8., [0.3, 0.28, 0.28]),
    (
        "pockets/prop_barrel.glb",
        55.2,
        19.8,
        0.,
        [0.32, 0.45, 0.32],
    ),
    (
        "pockets/prop_barrel.glb",
        54.4,
        21.0,
        30.,
        [0.32, 0.45, 0.32],
    ),
    (
        "pockets/prop_barrel.glb",
        22.5,
        46.2,
        0.,
        [0.32, 0.45, 0.32],
    ),
    (
        "camps/prop_firewood_heap.glb",
        40.,
        18.5,
        75.,
        [1.08, 0.45, 0.69],
    ),
    (
        "camps/prop_firewood_heap.glb",
        17.5,
        22.,
        160.,
        [1.08, 0.45, 0.69],
    ),
    ("pockets/prop_crate.glb", 24.6, 44.2, 15., [0.3, 0.28, 0.28]),
];

impl Ornaments {
    pub(super) fn prepare(site: Site, solids: &mut Vec<(Place, Vec3)>) -> EngineResult<Self> {
        let mut rng = engine::rng::SplitMix64(0x7408_0482);
        // A place in the estate frame: `yaw` turns it from facing +v,
        // `tilt` leans it (pitch, roll in degrees).
        let place = |u: f32, h: f32, v: f32, yaw: f32, tilt: [f32; 2]| {
            site.place(u, h, v, yaw)
                .with_pitch_deg(tilt[0])
                .with_roll_deg(tilt[1])
        };

        // Urns: on both gate piers, and four round the fountain's court,
        // the north-east one fallen on its side in the grass.
        let mut urns = vec![];
        for s in [-1f32, 1.] {
            urns.push(place(s * 4.2, 4.95, 0.4, 0., [0., 0.]));
        }
        for (u, v) in [(10.5, 73.5), (-10.5, 73.5), (10.5, 90.5)] {
            urns.push(place(u, RISE, v, 0., [0., 0.]));
            let at = site.point(u, RISE + 0.45, v);
            solids.push((Place::new(at.x, at.y, at.z), Vec3::new(0.46, 0.45, 0.46)));
        }
        urns.push(place(-11.2, RISE + 0.46, 91.6, 35., [0., 88.]));

        // The family plot: three rows, each stone its own of three kinds,
        // turned to face the court and leaning a little; a few sunk deep.
        let kinds = [
            "prop_thornwall_headstone_round",
            "prop_thornwall_headstone_shoulder",
            "prop_thornwall_grave_cross",
        ];
        let mut stones: Vec<Vec<Place>> = vec![vec![]; kinds.len()];
        let ([u0, u1], [v0, v1]) = GRAVES;
        let (cols, rows) = (6, 3);
        for row in 0..rows {
            for col in 0..cols {
                let u = u0 + (u1 - u0) * (col as f32 + 0.5) / cols as f32 + rng.range(-0.35, 0.35);
                let v = v0 + (v1 - v0) * (row as f32 + 0.5) / rows as f32 + rng.range(-0.3, 0.3);
                if rng.unit() < 0.12 {
                    continue; // lost to the grass
                }
                let kind = (rng.next_u64() % kinds.len() as u64) as usize;
                let sink = rng.range(0.0, 0.18);
                let tilt = [rng.range(-9., 6.), rng.range(-7., 7.)];
                stones[kind].push(place(u, RISE - sink, v, 180. + rng.range(-8., 8.), tilt));
                let at = site.point(u, RISE + 0.45, v);
                solids.push((
                    Place::new(at.x, at.y, at.z).with_yaw_deg(site.yaw()),
                    Vec3::new(0.32, 0.45, 0.1),
                ));
            }
        }

        // The dry fountain and the bronze Lady with her lantern.
        let [fu, fv] = super::FOUNTAIN;
        let fountain = vec![place(fu, RISE, fv, 180., [0., 0.])];
        // The orangery (its drum wall's solids are the stone's).
        let ([ou, ov], _) = super::ORANGERY;
        let orangery = vec![place(ou, RISE, ov, super::ORANGERY_DOOR_YAW, [0., 0.])];

        let mut out = vec![
            (levels("prop_thornwall_urn")?, urns),
            (levels("prop_thornwall_fountain")?, fountain),
            (levels("prop_thornwall_orangery")?, orangery),
        ];
        let mut yard: Vec<(&str, Vec<Place>)> = vec![];
        for (path, u, v, yaw, half) in YARD {
            let h = site.level(u, v);
            let p = place(u, h, v, yaw, [0., 0.]);
            match yard.iter_mut().find(|(k, _)| *k == path) {
                Some((_, ps)) => ps.push(p),
                None => yard.push((path, vec![p])),
            }
            let at = site.point(u, h + half[1], v);
            solids.push((
                Place::new(at.x, at.y, at.z).with_yaw_deg(site.yaw() + yaw),
                Vec3::from(half),
            ));
        }
        for (path, places) in yard {
            out.push((single(path, 90.)?, places));
        }
        for (id, places) in kinds.iter().zip(stones) {
            out.push((levels(id)?, places));
        }
        Ok(Self { kinds: out })
    }

    pub(super) fn spawn(self, world: &mut World) -> EngineResult<()> {
        for (levels, places) in self.kinds {
            if places.is_empty() {
                continue;
            }
            let lod = world.spawn_lod_prepared(levels)?;
            world.set_lod_places(lod, &places)?;
        }
        Ok(())
    }
}
