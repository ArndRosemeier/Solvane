//! Shared finishes for the plain medieval exports. Keep painted pieces and
//! explicit item dyes intact. Only the undyed base tunic gets a house braid.
use super::*;
use crate::{
    character::PEOPLES,
    portrait::Portrait,
};
use actors_core::cloth::Finish;
use engine::anim::SkinMesh;
use std::sync::OnceLock;

type Tile = (AlbedoMap, AlbedoMap);
static TWILL: OnceLock<Tile> = OnceLock::new();
static QUILT: OnceLock<Tile> = OnceLock::new();
static HIDE: OnceLock<Tile> = OnceLock::new();
static PLATE: OnceLock<Tile> = OnceLock::new();
static MAIL: OnceLock<Tile> = OnceLock::new();
static TUNICS: [OnceLock<Tile>; PEOPLES.len()] = [const { OnceLock::new() }; PEOPLES.len()];

// med-tunic's front panel is centred at U=.5. Keep the braid at the
// collar, with a short line of studs and a double border at the hem.
fn braid(u: f32, v: f32) -> f32 {
    let x = (u - 0.5).abs();
    let d = v - 0.845 - x.min(0.10) * 0.46;
    if x < 0.105 && d.abs() < 0.008 {
        let stitch = ((x * 72.0).fract() - 0.5).abs();
        let diamond = (stitch + (d * 85.0).abs() - 0.38).abs();
        if diamond < 0.13 || d.abs() > 0.006 {
            0.76
        } else {
            0.16
        }
    } else if x < 0.008 && (0.778..0.839).contains(&v) {
        let dy = (v - 0.788)
            .rem_euclid(0.019)
            .min((0.788 - v).rem_euclid(0.019));
        if x * x + dy * dy < 0.0045_f32.powi(2) {
            0.94
        } else {
            0.12
        }
    } else if (v - 0.414).abs() < 0.003 || (v - 0.427).abs() < 0.0018 {
        0.58
    } else {
        0.0
    }
}

fn bake(f: Finish, dyes: Option<([u8; 3], [u8; 3])>) -> Tile {
    const N: u32 = crate::character::CHARACTER_MAP_MAX;
    let mut colour = Vec::with_capacity((N * N * 4) as usize);
    let mut orm = Vec::with_capacity((N * N * 4) as usize);
    for j in 0..N {
        for i in 0..N {
            let u = (i as f32 + 0.5) / N as f32;
            let v = (j as f32 + 0.5) / N as f32;
            let s = f.sample(u, v);
            let mut rgb = [s.value; 3];
            if let Some((base, edge)) = dyes {
                let b = braid(u, v);
                rgb = std::array::from_fn(|k| {
                    let c = base[k] as f32 * (1.0 - b) + edge[k] as f32 * b;
                    (c * s.value as f32 / 221.0).round() as u8
                });
            }
            colour.extend(rgb);
            colour.push(255);
            orm.extend([255, s.roughness, 255, 255]);
        }
    }
    let map = |bytes: Vec<u8>| AlbedoMap {
        width: N,
        height: N,
        rgba: bytes.into(),
    };
    (map(colour), map(orm))
}

/// Only inspect the export path, with no reads on the calling thread.
fn people(dir: &Path) -> Option<usize> {
    let (people, body) = dir.parent()?.file_name()?.to_str()?.rsplit_once('-')?;
    if !matches!(body, "f" | "m") {
        return None;
    }
    PEOPLES.iter().position(|&p| p == people)
}

/// The dyes of a tailored garment: what the wearer chose, and for the undyed
/// tunic under everything the colours of the wearer's people.
pub(super) fn house(w: &Wear, dir: &Path) -> EngineResult<(Option<Srgb>, Option<Srgb>)> {
    if w.id != "tailored/tunic" || w.colour.is_some() {
        return Ok((w.colour, w.trim));
    }
    let Some(i) = people(dir) else {
        return Ok((None, None));
    };
    let p = Portrait::for_people(PEOPLES[i])?;
    Ok((Some(p.tunic), Some(p.trim)))
}

pub(super) fn apply(mesh: &mut SkinMesh, w: &Wear, dir: &Path) -> EngineResult<()> {
    if mesh.albedo.is_some() || mesh.uvs.is_empty() {
        return Ok(());
    }
    let (kind, slot) = match w.id.as_str() {
        "med-tunic" | "med-hose" | "med-mantle" => (Finish::Twill, &TWILL),
        "med-gambeson" => (Finish::Quilted, &QUILT),
        "med-jerkin" | "med-belt" | "medieval-boots" => (Finish::Leather, &HIDE),
        "med-cuirass" | "med-vambraces" | "med-greaves" | "med-pauldrons" => {
            (Finish::Plate, &PLATE)
        }
        "med-hauberk" | "med-coif" => (Finish::Mail, &MAIL),
        _ => return Ok(()),
    };
    let house = people(dir).filter(|_| w.id == "med-tunic" && w.colour.is_none());
    let (albedo, orm) = if let Some(i) = house {
        // Recolouring already accounted for the original garment's value.
        // Transfer its dye to the map so the edging can have its own colour.
        for c in &mut mesh.colors {
            *c = Vec4::new(1.0, 1.0, 1.0, c.w);
        }
        if let Some(t) = TUNICS[i].get() {
            t
        } else {
            let p = Portrait::for_people(PEOPLES[i])?;
            TUNICS[i].get_or_init(|| bake(kind, Some((p.tunic.0, p.trim.0))))
        }
    } else {
        slot.get_or_init(|| bake(kind, None))
    };
    mesh.albedo = Some(albedo.clone());
    if mesh.maps.orm.is_none() {
        mesh.maps.orm = Some(orm.clone());
        mesh.maps.roughness = 1.0;
    }
    if matches!(kind, Finish::Twill | Finish::Quilted) {
        mesh.maps.look = SurfaceLook::cloth([0.053, 0.043, 0.037]);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tunic_has_symmetric_braid_and_shared_dyes() {
        assert_eq!(
            people(Path::new("human-f/garments")),
            people(Path::new("human-m/garments"))
        );
        assert!(people(Path::new("human-f/garments")).is_some());
        assert_eq!(people(Path::new("solvane/garments")), None);
        assert!(braid(0.5, 0.788) > 0.0);
        assert_eq!(braid(0.45, 0.868), braid(0.55, 0.868));
        assert_eq!(braid(0.48, 0.62), 0.0);
    }
}
