//! Built with the gatehouse on its town worker. Only the metalwork is
//! visible beyond reading distance. The lettering has no UI or tick.
use super::*;
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub(super) fn letters() -> &'static BTreeMap<String, String> {
    static DATA: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../../data/world/veridia/embassy_letters.json"
        ))
        .expect("embassy dispatches")
    })
}

impl Embassy<'_> {
    pub(super) fn destination_board(&mut self) -> EngineResult<()> {
        let d = self.w.dye;
        let centre = v(0., 4.77, -4.92);
        let edge = &mut self.w.metal;
        block(edge, centre, v(5.18, 0.94, 0.16), 0.07, d.bronze)?;
        block(
            edge,
            centre - V::Z * 0.08,
            v(5.06, 0.83, 0.05),
            0.02,
            rgb(29, 34, 43),
        )?;
        for s in SIDES {
            let hanger = centre + V::X * s * 1.99;
            beam(
                edge,
                hanger + V::Y * 0.43,
                hanger + V::Y * 0.75,
                0.051,
                d.bronze,
            )?;
            let stud = centre + v(2.28 * s, 0., -0.1);
            taper(edge, stud, stud - V::Z * 0.075, 0.128, 0.035, d.bronze, 4)?;
            for y in [-0.31, 0.31] {
                edge.add_box(stud + V::Y * y, v(0.31, 0.019, 0.032), d.bronze)?;
            }
        }
        let font = match self.house {
            House::Crown | House::Canopy => SignFont::Noble,
            House::Moot | House::Forge => SignFont::Runic,
            House::Shire => SignFont::Friendly,
            _ => SignFont::Roman,
        };
        let mut name = Inscription::new(font, 4.12, 0.55).raised(
            self.station.destination_name(),
            0.047,
            rgb(255, 218, 141),
        )?;
        name.set_surface_material(SurfaceMaterial {
            metallic: 0.32,
            roughness: 0.39,
            emission: 0.35,
            ..SurfaceMaterial::DEFAULT
        });
        // The hall faces -Z. Turn the whole word so the face reads left to right.
        let position = self.at.to_matrix().transform_point3(centre - V::Z * 0.107);
        self.art.levels(
            vec![(name, 95.)],
            Place {
                position,
                ..self.at
            }
            .with_yaw_deg(self.station.yaw),
        );
        Ok(())
    }

    pub(super) fn dispatch(&mut self, scroll: V) -> EngineResult<()> {
        let text = letters().get(self.station.city).ok_or_else(|| {
            EngineError::InvalidValue(format!("No dispatch for {}", self.station.city))
        })?;
        let page = Inscription::new(SignFont::Calligraphy, 0.64, 0.46)
            .paragraph()
            .painted(text, rgb(49, 23, 11), rgb(247, 215, 161))?;
        // Left-hand desk on entry. The reader stands in the aisle looking along +X.
        let position = self.at.to_matrix().transform_point3(scroll + V::Y * 0.012);
        let at = Place {
            position,
            ..self.at
        }
        .with_yaw_deg(self.at.yaw_degrees - 90.)
        .with_pitch_deg(-90.);
        self.art.levels(vec![(page, 12.)], at);
        Ok(())
    }
}
