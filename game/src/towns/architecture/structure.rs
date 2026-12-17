//! Resolve variants using stable plot information only. Both planning and
//! worker preparation use this choice, even after the weather roof changes.
use super::{
    BuildingKind, Construction, CopperRoof, Entrance, RoofCover, RoofCraft, RoofKind, Street,
    TownBuilding, WallKind,
};

#[derive(Clone, Copy)]
pub(super) struct Profile {
    pub craft: Construction,
    pub copper: Option<CopperRoof>,
    pub watch: bool,
}

impl Profile {
    pub fn new(craft: impl Into<Construction>, b: &TownBuilding, industrial: &[usize]) -> Self {
        let craft = craft.into();
        let copper = (craft.roof == RoofCraft::Copper)
            .then(|| CopperRoof::choose(b, industrial.contains(&b.id)));
        let watch = craft.roof == RoofCraft::Fortress
            && b.hu.min(b.hv) >= 2.85
            && (b.kind == BuildingKind::Hall || b.seed % 5 == 0);
        Self {
            craft,
            copper,
            watch,
        }
    }

    pub fn still(self) -> bool {
        self.copper == Some(CopperRoof::Still)
    }

    pub fn shape(self, b: &mut TownBuilding) {
        use Street::*;
        match self.craft.street {
            Local => return,
            Crystal | Arbor => return canopy(b, self.craft.street),
            WarTent => {
                b.wall = WallKind::Stone;
                b.style.ashlar = false;
                b.style.stone = Some([169, 97 + (b.seed % 18) as u8, 72]);
                b.style.timber = Some([73, 44, 35]);
                b.style.paint = Some([127, 48, 34]);
                b.style.balcony = false;
                b.style.shutters = Some(0.);
            }
            Timber | Quay | Longhouse => {}
            Still => {
                b.style.balcony = false;
                b.style.shutters = Some(0.);
                b.style.stone = Some([165, 121, 82]);
                b.style.wash = Some(
                    [
                        [218, 148, 64],
                        [173, 90, 54],
                        [114, 155, 126],
                        [231, 178, 99],
                    ][(b.seed >> 3) as usize % 4],
                );
                b.style.timber = Some([55, 102, 91]);
                b.style.paint = Some([42, 127, 125]);
            }
            Terrace | StoneHall | Eclipse => {
                b.wall = WallKind::Stone;
                b.style.ashlar = true;
                b.style.balcony = false;
                b.style.shutters = Some(0.);
                if self.craft.street == Terrace {
                    b.style.stone = Some([207, 165 + (b.seed % 17) as u8, 135]);
                    b.style.paint = Some([38, 118, 110]);
                    b.style.timber = Some([105, 59, 38]);
                }
                if self.craft.street == Eclipse {
                    b.style.stone = Some([67, 59, 86]);
                    b.style.wash = Some([86, 76, 108]);
                    b.style.paint = Some([104, 61, 115]);
                    b.style.timber = Some([50, 39, 59]);
                    b.style.pointed = true;
                }
            }
        }
        if let Some(walls) = self.craft.walls {
            use solvane_areas::world::WallFabric::*;
            b.wall = match walls {
                Rubble | Ashlar => WallKind::Stone,
                Timber | TimberOnStone => WallKind::Timber,
                Plaster | PlasterOnStone => WallKind::Plaster,
            };
            b.style.ashlar = walls == Ashlar;
            b.style.stone_base = matches!(walls, TimberOnStone | PlasterOnStone);
        }
        if self.craft.entrance != Entrance::Wall {
            b.style.awning = None;
            b.style.balcony = false;
        }
        self.weather_roof(b);
    }

    fn weather_roof(self, b: &mut TownBuilding) {
        use RoofCraft::*;
        if self.craft.roof != Gable {
            b.style.no_jetty = true;
            b.style.spires = false;
        }
        match self.craft.roof {
            Original => unreachable!("engine and canopy keep their own roofs"),
            Fortress if self.watch => {
                b.cover = RoofCover::Flat;
                b.pitch = 0.;
            }
            Fortress | Hide => {
                // A sealed, pitched timber deck under the stretched skin. The
                // Engine uses the same ridge for chimney, smoke and interior.
                b.roof = RoofKind::Gable;
                b.ridge_along_u = false;
                b.cover = RoofCover::Shingle;
                let rise = (b.hu * (0.50 + ((b.seed >> 4) % 4) as f64 * 0.075)).min(3.35);
                b.pitch = rise / b.hu;
            }
            Gable | Ribbed => {
                b.roof = RoofKind::Gable;
                b.ridge_along_u = false;
                if self.craft.roof == Ribbed || b.cover == RoofCover::Flat {
                    b.cover = RoofCover::Shingle;
                    b.pitch = 0.61;
                }
            }
            Stepped | Fire | Eclipse => {
                b.cover = RoofCover::Slate;
                b.roof = RoofKind::Hip;
                b.pitch = 0.045;
            }
            Copper => {
                b.cover = RoofCover::Copper;
                b.pitch = [0.09, 0.16, 0.24, 0.32][(b.seed >> 6) as usize % 4];
                b.roof = if !b.attached && b.seed & 8 != 0 {
                    RoofKind::Gable
                } else {
                    RoofKind::Hip
                };
            }
        }
    }
}

fn canopy(b: &mut TownBuilding, style: Street) {
    // The original roof still closes the room, carries the chimney
    // and drains under the arches. Keep its axis and original covering.
    b.roof = RoofKind::Hip;
    b.pitch = 0.045;
    b.style.no_jetty = true;
    b.style.stone_base = false;
    b.style.spires = false;
    b.style.shutters = Some(0.);
    b.style.balcony = false;
    let v = (b.seed % 16) as u8;
    if style == Street::Crystal {
        b.wall = WallKind::Plaster;
        b.style.wash = Some([229 - v, 241 - v, 236 - v]);
        b.style.stone = Some([240 - v, 240 - v, 236 - v]);
        b.style.timber = Some([177, 191, 190]);
        b.style.paint = Some([58, 110 + v, 137]);
        b.style.ashlar = false;
        b.style.pointed = true;
    } else {
        b.wall = WallKind::Plaster;
        b.style.wash = Some([157 + v, 116 + v, 69 + v]);
        b.style.stone = Some([132, 112, 80]);
        b.style.timber = Some([105, 68 + v, 38]);
        b.style.paint = Some([61, 93 + v, 53]);
        b.style.pointed = false;
    }
}
