//! The worked portals of the tunnels people cut through a district's
//! blocks: at each mouth a wall of cut stone with a pointed arch, set
//! against the rock face. It is what tells a made tunnel from a natural
//! one before a traveller steps in. Built on the tile's worker.
use super::Looks;
use engine::{prelude::*, solids::Solid, stream::Tile};
use solvane_areas::{
    continent::{Continent, PassageKind, Way},
    noise::hash3,
};

/// Stone beside the opening and over its point, metres.
const SHOULDER: f32 = 2.4;
const LINTEL: f32 = 2.2;
/// How thick the portal's wall is, and how far it stands out of the face.
const DEPTH: f32 = 1.8;
const PROUD: f32 = 0.7;
/// The stone look of the portals: the plain face of old Silver Concord
/// blocks (the joints are the masonry's own).
const LOOK: &str = "concord_block";

/// A made tunnel's portal: where its middle stands, the way out of the
/// tunnel there, and the opening's span and height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Portal {
    pub at: Vec2,
    pub out: Vec2,
    pub span: f32,
    pub height: f32,
}

/// The portals of one way through the blocks: none for a natural passage,
/// one at each mouth of a made one, at the rock's face.
pub fn portals(land: &Continent, way: &Way) -> Vec<Portal> {
    if way.kind != PassageKind::Made {
        return vec![];
    }
    let (span, height) = (way.wide_m[0], way.high_m[0]);
    way.mouths
        .iter()
        .map(|(mouth, out)| {
            let (mouth, out) = (Vec2::from_array(*mouth), Vec2::from_array(*out));
            // From the first roofed station out to where the roof ends.
            let face = (1..=16)
                .map(|k| mouth + out * (k as f32 * 0.5))
                .find(|p| land.rock_at(p.x, p.y).is_none())
                .unwrap_or(mouth + out * 8.);
            Portal {
                at: face + out * (PROUD - DEPTH * 0.5),
                out,
                span,
                height,
            }
        })
        .collect()
}

/// The owner is the tile the portal's middle stands in.
pub fn stream(land: &Continent, tile: &mut Tile, looks: &Looks) -> EngineResult<()> {
    let (min, max) = (tile.min(), tile.max());
    let near = |b: &[f32; 4]| min.x <= b[2] && max.x >= b[0] && min.y <= b[3] && max.y >= b[1];
    for d in land.districts.iter().filter(|d| near(&d.bbox)) {
        for (w, way) in d.ways().iter().enumerate() {
            for (k, portal) in portals(land, way).into_iter().enumerate() {
                if !tile.contains(portal.at.x, portal.at.y) {
                    continue;
                }
                let seed = hash3(land.map.seed ^ 0x9047, w as i64, k as i64) as u32;
                build(land, tile, looks, &portal, seed)?;
            }
        }
    }
    Ok(())
}

fn build(land: &Continent, tile: &mut Tile, looks: &Looks, p: &Portal, seed: u32) -> EngineResult<()> {
    // The opening is the tunnel's own section: upright to the spring, then
    // a point (areas' `Opening::ceiling`).
    let spring = p.height * 0.55;
    let size = Vec3::new(p.span + 2. * SHOULDER, p.height + LINTEL, DEPTH);
    let masonry = Masonry {
        missing: 0.004,
        chipped: 0.5,
        ..Masonry::default()
    };
    let wall = Architecture::pointed(size, p.span, spring, p.height - spring, &masonry, seed)?;
    let yaw = p.out.x.atan2(p.out.y).to_degrees();
    // The foot a little into the ground, so no gap shows under a jamb.
    let foot = Vec3::new(p.at.x, land.height(p.at.x, p.at.y) - 0.4, p.at.y);
    let turn = Quat::from_rotation_y(yaw.to_radians());
    for (place, half) in wall.solids() {
        let centre = foot + turn * place.position;
        let solid = Solid::cuboid(centre, *half, yaw);
        if solid.is_valid() {
            tile.add_solid(solid);
        }
    }
    if !looks.has(LOOK) {
        return Err(EngineError::InvalidValue(format!("tunnel portals: no stone look '{LOOK}'")));
    }
    let mesh = looks.finish(wall.into_mesh(), LOOK)?;
    tile.spawn(mesh, Place::new(foot.x, foot.y, foot.z).with_yaw_deg(yaw));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::{areas_dir, game_area, game_continent};

    #[test]
    #[ignore = "slow: builds Veridia"]
    fn every_made_tunnel_has_a_portal_at_each_mouth_facing_out() {
        let data = areas_dir().parent().unwrap().to_owned();
        let c = game_continent(&data, game_area().unwrap(), 8.).unwrap();
        let mut made = 0;
        for way in c.districts.iter().flat_map(|d| d.ways()) {
            let stand = portals(&c, &way);
            if way.kind != PassageKind::Made {
                assert!(stand.is_empty(), "a portal on a natural passage");
                continue;
            }
            made += 1;
            assert_eq!(stand.len(), 2, "a portal at each mouth");
            for p in &stand {
                // On the way through, open sky before it and the roof behind it.
                assert!(c.on_passage(p.at.x, p.at.y, 0.));
                let (front, back) = (p.at + p.out * 4., p.at - p.out * 4.);
                assert!(c.rock_at(front.x, front.y).is_none(), "rock before the portal at {front}");
                assert!(c.rock_at(back.x, back.y).is_some(), "no roof behind the portal at {back}");
                assert!(p.span >= 7. && p.height >= 7.);
            }
            assert!(stand[0].out.dot(stand[1].out) < -0.9, "the two portals face apart");
        }
        assert!(made >= 1, "no made tunnel on the map");
    }
}
