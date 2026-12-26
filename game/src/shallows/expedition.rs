//! Shared positions for field prompts and meshes. The link only opens if
//! both the sea surface and a dry landing in the actual pier chamber exist.
use super::*;
use solvane_rules::quests::dives::{finds, Find};

#[derive(Clone, Copy)]
pub(super) struct Marker {
    pub find: &'static Find,
    pub bed: Vec3,
    pub passage: Option<[f32; 3]>,
}

impl Marker {
    pub(super) fn handle(self) -> [f32; 3] {
        (self.bed + Vec3::Y * solvane_rules::quests::dives::HANDLE_Y).to_array()
    }
}

#[derive(Clone, Default)]
pub struct Expedition(
    pub(super) Vec<Marker>,
    pub(super) Vec<(Vec3, Vec<(Place, Vec3)>)>,
);

impl Expedition {
    pub fn survey(c: &Continent) -> Result<Self, String> {
        if Site::locate(c).is_none() {
            return Ok(Self::default());
        }
        let mut sites = Vec::new();
        let pier = c
            .dungeons
            .iter()
            .find(|w| w.id() == crate::dungeon::underways::ID);
        for f in finds() {
            let [x, z] = f.at;
            let y = if f.id == "coast/return" {
                let Some(w) = pier else { continue };
                let ([_, floor, _], _) = w.chamber_spot("net_pier", [0.4375, 0.])?;
                w.dry_floor_below([x, floor + 1., z], 2.)
                    .ok_or("Blackwater siphon needs dry footing")?
            } else {
                c.height(x, z)
            };
            sites.push(Marker {
                find: f,
                bed: Vec3::new(x, y, z),
                passage: None,
            });
        }
        if let Some(i) = sites.iter().position(|m| m.find.id == "coast/return") {
            let j = sites
                .iter()
                .position(|m| m.find.id == "coast/hatch")
                .ok_or("missing siphon")?;
            let at = sites[j].bed;
            let sea = c.water_level(at.x, at.z).ok_or("dry outer siphon")?;
            sites[i].passage = Some([at.x, sea, at.z]);
            sites[j].passage = Some((sites[i].bed + Vec3::Y * (quarter::HATCH_TOP + 0.02)).to_array());
        } else {
            sites.retain(|m| m.find.id != "coast/hatch");
        }
        let [x, z] = SHED;
        let walls = walls(c, Vec3::new(x, c.height(x, z), z), &sites);
        Ok(Self(sites, walls))
    }

    pub fn install(&self, host: &mut crate::host::Host) -> Result<(), String> {
        for (base, parts) in &self.1 {
            let boxes = crate::dungeon::fittings::boxes(parts);
            host.install_built_cover(crate::host::BuiltCover::new(boxes, base.y));
        }
        for m in &self.0 {
            host.install_find(m.find, m.handle(), m.passage)?;
        }
        Ok(())
    }
}

/// Matching walk and line-of-sight boxes. Keep the shed open to the
/// east and the wreck split along its keel. No ceiling crosses a dive.
pub(super) fn walls(c: &Continent, shed: Vec3, markers: &[Marker]) -> Vec<(Vec3, Vec<(Place, Vec3)>)> {
    let mut groups = Vec::new();
    let mut parts = Vec::new();
    let mut piece = |base: Vec3, x, y, z, w, h, d| {
        let p = base + Vec3::new(x, y, z);
        parts.push((Place::new(p.x, p.y, p.z), Vec3::new(w, h, d) * 0.5));
    };
    piece(shed, -1.57, 1.08, 0., 0.11, 2.51, 4.14);
    piece(shed, 0., 2.34, 0., 3.46, 0.22, 4.23);
    piece(shed, 0.084, 0.038, 0., 3.196, 0.14, 4.16);
    for side in [-1., 1.] {
        piece(shed, 0., 1.076, side * 1.996, 3.19, 2.49, 0.12);
        piece(shed, 0., 0.3, side * 1.56, 2.46, 0.6, 0.44);
    }
    groups.push((shed, parts));
    for m in markers {
        let mut parts = Vec::new();
        let mut wall = |p: Vec3, size: Vec3| {
            let at = m.bed + p;
            parts.push((Place::new(at.x, at.y, at.z), size * 0.5));
        };
        match m.find.id.as_str() {
            "coast/wreck" => {
                for s in [-1., 1.] {
                    for i in -2..=2 {
                        let t = i as f32 * 0.4;
                        wall(
                            Vec3::new(s * (2.15 - 0.58 * t * t), 0.94, t * 4.12),
                            Vec3::new(0.39, 1.92, 1.65),
                        );
                    }
                }
            }
            "coast/bell" => {
                for s in [-1., 1.] {
                    for j in 0..4 {
                        let h = if (s < 0. && j == 3) || (s > 0. && j == 0) {
                            1.13
                        } else {
                            2.63
                        };
                        wall(
                            Vec3::new(
                                s * 2.761,
                                0.735 - 0.127 * j as f32 + h / 2.,
                                -10.38 + 2.07 * j as f32,
                            ),
                            Vec3::new(0.47, h, 0.47),
                        );
                    }
                }
                for (i, degrees) in [-145_f32, -100., -60., -21., 21., 60., 100., 145.]
                    .into_iter()
                    .enumerate()
                {
                    let h = if i == 0 || i == 6 { 1.33 } else { 3.38 };
                    wall(
                        quarter::radial(degrees.to_radians()) * 2.421 + Vec3::Y * (0.308 + h / 2.),
                        Vec3::new(0.49, h, 0.49),
                    );
                }
            }
            _ => continue,
        }
        if m.find.id == "coast/bell" {
            parts.extend(quarter::ruins::solids(&|x, z| c.height(x, z), m.bed));
        }
        groups.push((m.bed, parts));
        if m.find.id == "coast/bell" {
            let land = |x, z| c.drawn_height(x, z);
            let [x, z] = quarter::toll::at(m.find.at);
            let toll = Vec3::new(x, land(x, z), z);
            groups.push((toll, quarter::toll::solids(&land, toll)));
        }
    }
    groups
}
