//! Buried kerbs and survey stones give a traveller a line to follow
//! between patches of paving. One batch per occupied tile on its worker.
use super::{add_box, Land};
use engine::{prelude::*, stream::Tile};
use solvane_areas::{
    continent::Continent,
    noise::{hash3, unit},
    recipes::RoadUse,
};

pub(super) fn stream(land: &Land, c: &Continent, tile: &mut Tile) -> EngineResult<()> {
    let origin = tile.centre();
    let mut batch = None;
    for road in c.districts.iter().flat_map(|d| d.old_roads()) {
        let survival = match road.state {
            RoadUse::Maintained => 1.,
            RoadUse::Repurposed => 0.62,
            RoadUse::Abandoned => 0.41,
            RoadUse::Forgotten => 0.24,
        };
        for segment in road.line.windows(2) {
            let start = Vec2::from(segment[0]);
            let end = Vec2::from(segment[1]);
            if (start.min(end) - Vec2::splat(4.)).cmpgt(tile.max()).any()
                || (start.max(end) + Vec2::splat(4.)).cmplt(tile.min()).any()
            {
                continue;
            }
            let length = start.distance(end);
            let dir = (end - start).normalize();
            let seed = hash3(c.map.seed, start.x as i64, start.y as i64);
            for k in 0..(length / 1.6) as i64 {
                let middle = start + dir * (k as f32 * 1.6 + 0.8);
                for side in [-1, 1] {
                    let marker = k % 40 == 7 && (k == 7 || side == 1);
                    let roll = unit(hash3(seed, k, side));
                    if !marker && unit(hash3(seed ^ 0x335, k / 6, side)) + 0.2 * roll > survival {
                        continue;
                    }
                    let p = middle
                        + dir.perp() * side as f32 * if marker { 3.1 } else { 2.25 + 0.15 * roll };
                    if !tile.contains(p.x, p.y)
                        || c.slope(p.x, p.y) > 0.33
                        || c.road_at(p.x, p.y)
                            .is_some_and(|r| r.distance < r.width_m * 0.5 + 1.)
                        || land.building_clear(p.x, p.y)
                        || land.pocket_clear(p.x, p.y)
                        || c.water_level(p.x, p.y).is_some()
                    {
                        continue;
                    }
                    let foot = Vec3::new(p.x - origin.x, c.height(p.x, p.y) - 0.25, p.y - origin.y);
                    let yaw = Quat::from_rotation_y(dir.x.atan2(dir.y) + (roll - 0.5) * 0.18);
                    let mesh = batch.get_or_insert_with(Mesh::new);
                    let mut block = |base, size| {
                        add_box(
                            mesh,
                            &Mat4::from_rotation_translation(yaw, foot + Vec3::Y * base),
                            size,
                            Color::WHITE,
                        )
                    };
                    if marker {
                        let h = 0.55 + survival * 0.6 + roll * 0.35;
                        block(0., Vec3::new(0.82, 0.49, 0.82))?;
                        block(0.48, Vec3::new(0.48, h, 0.48))?;
                        if roll < survival {
                            block(0.47 + h, Vec3::new(0.64, 0.15, 0.64))?;
                        }
                    } else {
                        block(0., Vec3::new(0.30, 0.31 + roll * 0.09, 1.10 + roll * 0.32))?;
                    }
                }
            }
        }
    }
    if let Some(mesh) = batch {
        tile.spawn(
            land.looks.finish(mesh, "concord_block")?,
            Place::new(origin.x, 0., origin.y),
        );
    }
    Ok(())
}
