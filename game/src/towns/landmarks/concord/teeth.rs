//! The Drowned Teeth in the channel west of the bridge. The land there gives
//! smooth cones; the rock that shows is laid over them: sheets standing on
//! edge along one strike, jointed into blocks, the hard ones left proud and
//! every top a rough break.
use super::*;
use crate::dungeon::landmarks::hewn::{self, Dress};
use solvane_areas::noise::Rng;

/// The ridge of the map that raises them, a tooth at each of its points.
const RIDGE: &str = "drowned_teeth";
/// A joint block along the strike and up the sheet, m, and how far round a tooth is laid.
const JOINT: [f32; 2] = [5.6, 6.8];
const REACH: f32 = 38.;
/// Rock is laid from below the lowest wave up, and never over deep water.
const FOOT: f32 = -4.5;
const SEA_WORN: Dress = Dress {
    chip_m: 0.3,
    worn: 0.6,
};
/// Where the block above has gone, the top is one rough break.
const SNAPPED: Dress = Dress {
    chip_m: 1.3,
    worn: 0.85,
};

pub(super) fn build(land: &Continent, art: &mut Art) -> EngineResult<()> {
    let Some(ridge) = land.map.ridges.iter().find(|r| r.id == RIDGE) else {
        return Ok(());
    };
    for (i, &[x, z]) in ridge.line.iter().enumerate() {
        art.outpost(|post| tooth(post, land, x, z, i as u64))?;
    }
    Ok(())
}

/// One sheet of rock, standing on edge: where it lies across the strike, how
/// its joints are shifted, and how far each length of it stands over the land.
struct Sheet {
    mid: f32,
    half: f32,
    shift: [f32; 2],
    stands: Vec<f32>,
}

fn sheets(rng: &mut Rng) -> Vec<Sheet> {
    let mut all = vec![];
    let mut from = -REACH;
    while from < REACH {
        let half = rng.range([0.9, 2.3]);
        // A hard sheet is left standing where its neighbours broke away.
        let proud = if rng.f32() < 0.35 {
            rng.range([5., 11.])
        } else {
            rng.range([0., 2.5])
        };
        let lengths = (2. * REACH / JOINT[0]) as usize + 3;
        all.push(Sheet {
            mid: from + half,
            half,
            shift: [rng.range([0., JOINT[0]]), rng.range([0., JOINT[1]])],
            stands: (0..lengths)
                .map(|_| proud * rng.range([0.4, 1.]) + rng.range([1.4, 4.]))
                .collect(),
        });
        from += half * 2.;
    }
    all
}

fn tooth(art: &mut Art, land: &Continent, x: f32, z: f32, seed: u64) -> EngineResult<()> {
    let mut rng = Rng::new(seed * 1013 + 77);
    let sea = land.map.frame.sea_level_m;
    let at = Place::new(x, sea, z);
    // One strike for the whole reef, a little out from tooth to tooth.
    let lie = Place::default()
        .with_yaw_deg(rng.range([28., 44.]))
        .with_pitch_deg(rng.range([17., 25.]));
    let frame = lie.to_matrix();
    let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|d| frame.transform_vector3(d));
    let sheets = sheets(&mut rng);
    let spot = |s: &Sheet, u: i32, v: i32| {
        let along = u as f32 * JOINT[0] + s.shift[0] - REACH;
        axes[0] * along + axes[1] * (v as f32 * JOINT[1] + s.shift[1]) + axes[2] * s.mid
    };
    let rock = |k: usize, u: i32, v: i32| {
        let Some(s) = sheets.get(k) else { return false };
        let Some(stands) = usize::try_from(u).ok().and_then(|u| s.stands.get(u)) else {
            return false;
        };
        let p = spot(s, u, v);
        let ground = land.height(x + p.x, z + p.z) - sea;
        // The foot is worn low, the crown stands ragged.
        let ragged = (ground / 14.).clamp(0.25, 1.2);
        ground > FOOT && p.y < ground + stands * ragged - 1.
    };
    let mut stone = Mesh::new();
    for (k, s) in sheets.iter().enumerate() {
        for u in 0..s.stands.len() as i32 {
            for v in -7..=10 {
                let p = spot(s, u, v);
                if p.y < FOOT || !rock(k, u, v) {
                    continue;
                }
                let top = !rock(k, u, v + 1);
                let beside = [(k.wrapping_sub(1), u), (k + 1, u), (k, u - 1), (k, u + 1)];
                if !top && beside.iter().all(|&(k, u)| rock(k, u, v)) {
                    continue;
                }
                // Each joint is open, and no face lies in the plane of the one above.
                let odd = (u + v).rem_euclid(2) as f32;
                let half = Vec3::new(
                    JOINT[0] * 0.5 * (rng.range([0.985, 0.997]) - 0.022 * odd),
                    JOINT[1] * 0.5 * rng.range([1., 1.06]),
                    s.half * 1.03,
                );
                let out = (odd - 0.5) * 0.18 + rng.range([-0.05, 0.05]);
                let c = p + axes[1] * rng.range([-0.7, 0.7]) + axes[2] * out;
                // Black where the sea keeps it wet, pale where birds sit.
                let wet = ((c.y - 0.6) / 2.4).clamp(0., 1.);
                let tone = rng.range([0.84, 1.12]) * (0.55 + 0.45 * wet);
                let dye = rgb(
                    (206. * tone) as u8,
                    (194. * tone) as u8,
                    (200. * tone) as u8,
                );
                let dress = if top { SNAPPED } else { SEA_WORN };
                hewn::block(&mut stone, c, axes, half, dye, dress, &mut rng)?;
                if c.y + half.y > -2. {
                    art.solid(
                        Place {
                            position: at.position + c,
                            ..lie
                        },
                        half,
                    );
                }
            }
        }
    }
    hewn::stone_of("granite", 3.4, &mut stone)?;
    stone.set_growth(Growth {
        moss: 0.14,
        lichen: 0.2,
        stains: 0.45,
    })?;
    art.add(stone, at);
    Ok(())
}
