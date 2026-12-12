//! Which ground round a start town a walker reaches from its gate, and its
//! starter camps on it, as a picture (no GPU):
//! `cargo run --release -p solvane_game --example gate_reach -- <town> <out.ppm> [size_m] [px]`
//!
//! Shaded relief; tinted green where the ground is reached on foot from the
//! roads out of the town (slopes a character walks up), red where it is
//! walkable but cut off; starter camps as yellow (reached) or magenta
//! (cut off) squares, their walks as dots.
use solvane_areas::dungeon::Warren;
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use solvane_game::ambient::CritterLand;
use solvane_game::encounters::CreatureLooks;
use solvane_rules::Rules;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().collect();
    let town = a.get(1).cloned().unwrap_or_else(|| "grom_vash".into());
    let out = a.get(2).cloned().unwrap_or_else(|| "gate_reach.ppm".into());
    let size: f32 = a.get(3).and_then(|v| v.parse().ok()).unwrap_or(1800.0);
    let px: usize = a.get(4).and_then(|v| v.parse().ok()).unwrap_or(900);
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let rules = Rules::load(&data).map_err(|e| e.to_string())?;
    let mut looks =
        CreatureLooks::load(&data.join("looks/creatures.json")).map_err(|e| e.to_string())?;
    solvane_game::humanoids::HumanoidSpec::load(&data)?.register(&mut looks);
    let map = WorldMap::load(&data, "veridia").map_err(|e| e.to_string())?;
    let area =
        Arc::new(Area::load(&data.join("areas"), &map.maps[0].id).map_err(|e| e.to_string())?);
    let base = solvane_game::land::continent(&data, "veridia", Some(area.clone()), 8.0)
        .map_err(|e| e.to_string())?
        .with_dungeons(
            Warren::load_all(&data.join("dungeons"))
                .map_err(|e| e.to_string())?
                .into_iter()
                .map(Arc::new)
                .collect(),
        );
    let pockets = Arc::new(
        solvane_areas::pockets::PocketPlan::load(&data, "veridia", &base)
            .map_err(|e| e.to_string())?,
    );
    let continent = Arc::new(base.with_pockets(pockets));
    let place = continent
        .map
        .places
        .iter()
        .find(|p| p.id == town)
        .ok_or("no such place")?
        .clone();
    let reach = solvane_areas::life::Reach::from_town(&continent, &place, size * 0.5);
    let land = CritterLand {
        area,
        continent: continent.clone(),
    };
    let life = solvane_game::life_camps::camps(&data, &land, &rules, &looks)?;
    let c = &continent;
    let (cx, cz) = (place.at[0], place.at[1]);
    let step = size / px as f32;
    let mut img = vec![0u8; px * px * 3];
    for j in 0..px {
        for i in 0..px {
            let x = cx - size * 0.5 + i as f32 * step;
            let z = cz - size * 0.5 + j as f32 * step;
            let h = c.height(x, z);
            let hx = c.height(x + step, z) - h;
            let hz = c.height(x, z + step) - h;
            let n = [-hx / step, 1.0, -hz / step];
            let l =
                (n[0] * -0.6 + n[1] * 0.6 + n[2] * -0.5) / (n[0] * n[0] + 1.0 + n[2] * n[2]).sqrt();
            let s = l.clamp(0.0, 1.0) * 170.0 + (h * 0.4).clamp(0.0, 60.0);
            let mut px3 = [s, s, s];
            match reach.state([x, z]) {
                Some(true) => px3 = [s * 0.7, s * 0.7 + 60.0, s * 0.7],
                Some(false) => px3 = [s * 0.7 + 70.0, s * 0.6, s * 0.6],
                None => {}
            }
            if (hx * hx + hz * hz).sqrt() / step > solvane_areas::life::rules::REACH_SLOPE {
                px3 = [90.0, 20.0, 20.0];
            }
            let k = (j * px + i) * 3;
            for (o, v) in img[k..k + 3].iter_mut().zip(px3) {
                *o = v.clamp(0.0, 255.0) as u8;
            }
        }
    }
    let mut dot = |p: [f32; 2], r: i32, col: [u8; 3]| {
        let i = ((p[0] - cx + size * 0.5) / step) as i32;
        let j = ((p[1] - cz + size * 0.5) / step) as i32;
        for dj in -r..=r {
            for di in -r..=r {
                let (u, v) = (i + di, j + dj);
                if u >= 0 && v >= 0 && (u as usize) < px && (v as usize) < px {
                    let k = (v as usize * px + u as usize) * 3;
                    img[k..k + 3].copy_from_slice(&col);
                }
            }
        }
    };
    let (mut ok, mut cut) = (0, 0);
    for camp in life.camps.iter().filter(|c| {
        c.id.starts_with(&format!("{town}_start_")) || c.id.starts_with(&format!("{town}_roamer_"))
    }) {
        let good = reach.reached(camp.at)
            && camp.patrol.as_ref().is_none_or(|p| {
                p.route
                    .iter()
                    .all(|q| reach.reached([camp.at[0] + q[0], camp.at[1] + q[1]]))
            });
        if good {
            ok += 1
        } else {
            cut += 1;
            println!(
                "cut off: {} at {:.0} {:.0}",
                camp.id, camp.at[0], camp.at[1]
            );
        }
        let col = if good { [255, 230, 0] } else { [255, 0, 255] };
        if let Some(p) = &camp.patrol {
            for q in &p.route {
                dot([camp.at[0] + q[0], camp.at[1] + q[1]], 1, col);
            }
        }
        dot(camp.at, 4, col);
    }
    println!("{town}: {ok} camps reached, {cut} cut off");
    let mut f = std::fs::File::create(&out).map_err(|e| e.to_string())?;
    write!(f, "P6\n{px} {px}\n255\n").map_err(|e| e.to_string())?;
    f.write_all(&img).map_err(|e| e.to_string())?;
    println!("wrote {out}");
    Ok(())
}
