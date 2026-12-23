//! Dress patches of sand between reef footprints on the shoal worker.
//! Reserve short, gently sloping routes before animating anything.
use super::*;
use crate::land::seabed;
use solvane_base::flat;

#[derive(Default)]
pub(in crate::shallows) struct Plan {
    pub(super) props: [Vec<Place>; 5],
    pub(super) dens: BTreeMap<Home, Den>,
    pub(super) kit: Option<Kit>,
}

impl Plan {
    pub(in crate::shallows) fn finish(&mut self, make: bool) -> EngineResult<()> {
        if make && self.props.iter().any(|b| !b.is_empty()) {
            self.kit = Some(Kit::load()?);
        }
        Ok(())
    }

    /// The reserved expedition beach has its own gaps between the gardens.
    /// The jar is just outside the clear lane west of the book.
    pub(in crate::shallows) fn beach(&mut self, c: &Continent, site: Site) {
        let p = site.bed;
        for (i, (dx, dz, yaw, kind)) in [
            (-6.25, 2.52, -90., Kind::Octopus),
            (-4.2, -2.50, -90., Kind::Crab),
            (4.2, 2.5, 90., Kind::Crab),
            (10.4, -2.55, 90., Kind::Octopus),
            (-14.4, -2.45, 90., Kind::Crab),
        ]
        .into_iter()
        .enumerate()
        {
            let at = [p.x + dx, p.z + dz];
            self.den(c, Home::Beach(i), at, yaw, kind);
            self.scatter(c, at, yaw, i as u64 + 31);
        }
        if let Some([x, z]) = gardens::wreck() {
            self.den(c, Home::Wreck, [x - 7., z - 8.5], -105., Kind::Octopus);
            self.scatter(c, [x - 7., z - 8.5], -105., 275);
        }
    }

    /// The same open corners used for the fish nurseries. Animal homes
    /// are sparser than shell beds. Pottery belongs near the coast.
    pub(in crate::shallows) fn corner(
        &mut self,
        c: &Continent,
        key: [i64; 2],
        seed: u64,
        w: seabed::Water,
    ) {
        if !w.sea || w.level - w.bed.y > 24. {
            return;
        }
        let mut rng = Rng::new(seed);
        let yaw = rng.range([0., 360.]);
        let at = [w.bed.x, w.bed.z];
        self.scatter(c, at, yaw, seed);
        if rng.chance(0.82) {
            let octopus = w.level - w.bed.y < 15. && rng.chance(0.34);
            self.den(
                c,
                Home::Wild(key),
                at,
                yaw,
                if octopus { Kind::Octopus } else { Kind::Crab },
            );
        }
    }

    pub(in crate::shallows) fn mouth(&mut self, c: &Continent, spot: Vec3, other: Vec3, seed: u64) {
        // Point away from the cave, so shells rest on sand beyond its lip.
        let yaw = flat::yaw_to(other, spot);
        let frame = flat::Frame::new(spot, yaw);
        self.scatter(c, frame.to_world([0., 1.4]), yaw, seed);
    }

    fn scatter(&mut self, c: &Continent, at: [f32; 2], yaw: f32, seed: u64) {
        let frame = flat::Frame::new(at, yaw);
        let mut rng = Rng::new(seed ^ 0xBEAC);
        for (index, dx, dz) in [
            (STAR, 0.64, 0.52),
            (SCALLOP, 0.86, 1.04),
            (WHELK, -0.75, 0.26),
            (SCALLOP, -0.88, 1.27),
            (WHELK, 0.70, 1.68),
            (STAR, -0.62, 1.91),
            (SCALLOP, 0.55, 2.38),
            (WHELK, 0.93, 2.55),
        ] {
            let [x, z] =
                frame.to_world([dx + rng.range([-0.07, 0.07]), dz + rng.range([-0.08, 0.08])]);
            let Some(p) = sand_point(c, x, z) else {
                continue;
            };
            let palette = if index == STAR {
                [rgb(255, 255, 255), rgb(195, 109, 255), rgb(255, 197, 101)]
            } else {
                [rgb(255, 255, 255), rgb(253, 201, 158), rgb(236, 212, 255)]
            };
            let place = Place::new(x, p.y, z)
                .with_yaw_deg(rng.range([0., 360.]))
                .with_tint(palette[rng.count([0, 2]) as usize])
                .with_scale(rng.range([0.60, 1.08]));
            self.props[index].push(place);
        }
    }

    fn den(&mut self, c: &Continent, id: Home, at: [f32; 2], yaw: f32, kind: Kind) {
        let frame = flat::Frame::new(at, yaw);
        let mut path = [Vec3::ZERO; 9];
        for i in 0..path.len() {
            let [x, z] = frame.to_world([0., i as f32 * 0.25 - 0.25]);
            let Some(p) = sand_point(c, x, z) else { return };
            if i > 0 && (path[i - 1].y - p.y).abs() > 0.047 {
                return;
            }
            path[i] = p;
        }
        let p = path[1];
        let place = Place::new(p.x, p.y, p.z).with_yaw_deg(yaw);
        match kind {
            Kind::Octopus => self.props[JAR].push(place),
            Kind::Crab => {
                self.props[SLATE].push(place);
                let [x, z] = frame.to_world([0.055, -0.17]);
                self.props[STAR].push(
                    Place::new(x, p.y + 0.317, z)
                        .with_scale(0.73)
                        .with_yaw_deg(yaw),
                );
            }
        }
        self.dens.insert(id, Den { path, yaw, kind });
    }
}

fn sand_point(c: &Continent, x: f32, z: f32) -> Option<Vec3> {
    let w = seabed::water(c, x, z)?;
    if !w.sea || w.level - w.bed.y < 1.1 || c.under_deck(x, z) || c.dungeon_at(x, z).is_some() {
        return None;
    }
    if c.map.id == "veridia"
        && solvane_rules::quests::dives::finds()
            .iter()
            .any(|f| f.wet && flat::dist(f.at, [x, z]) < 1.65)
    {
        return None;
    }
    Some(w.bed)
}
