//! The war fronts on the map, the minimap and the HUD (host_front.rs keeps
//! them): a mark where the line stands, and near a front a gauge of it.

use crate::host::Host;
use crate::intent::PlayerId;
use engine::egui::{pos2, vec2, Align2, Pos2, Rect, Vec2};
use engine::ui_skin::{SkinUi, Tooltip};
use solvane_base::flat;

const ICON: &str = "img/map/battle.webp";
/// The gauge shows this close to the ground they fight over (m from its middle).
const NEAR_M: f32 = 190.0;
/// The gauge under the location plaque of the minimap.
const GAUGE: Vec2 = vec2(196.0, 46.0);
/// The mark on the gauge: crossed swords.
const SWORDS: &str = "icons/menu/pet_attack.webp";

/// How one front stands, for this frame's drawing.
pub struct FrontMark<'a> {
    pub name: &'a str,
    pub levels: [u32; 2],
    /// Where the line is on the ground (x, z), and as a share of the way
    /// from side 0's gate to side 1's.
    pub at: [f32; 2],
    pub line: f32,
    pub middle: [f32; 2],
    pub sides: [&'a str; 2],
    /// The picture of each side's cloth (side 0 holds the west).
    cloth: [String; 2],
    /// The side the player fights for.
    pub sworn: Option<usize>,
    /// The side that hunts the player, and the sides that would take them.
    pub hunted: Option<usize>,
    pub takes: [bool; 2],
    /// The side whose champion lies slain.
    pub broken: Option<usize>,
}

/// Every front as it stands for `who`.
pub fn marks<'a>(host: &'a Host, who: PlayerId) -> Vec<FrontMark<'a>> {
    let name = |id: &str| host.rules().faction(id).map_or("", |f| f.name.as_str());
    host.front_views()
        .enumerate()
        .map(|(n, v)| FrontMark {
            name: &v.front.name,
            levels: v.front.levels,
            at: v.front.point(v.line, 0.0),
            line: v.line,
            middle: v.front.centre(),
            sides: [0, 1].map(|s| name(&v.front.sides[s].faction)),
            cloth: [0, 1].map(|s| format!("img/map/front_{}.webp", v.front.sides[s].faction)),
            sworn: host.sworn_to(n, who),
            hunted: host.hunted_by(n, who),
            takes: [0, 1].map(|side| host.front_takes(n, side, who)),
            broken: v.broken,
        })
        .collect()
}

impl FrontMark<'_> {
    /// What it says about itself, in a line or two.
    fn news(&self) -> String {
        if let Some(b) = self.broken {
            return format!("The {} are broken for now", self.sides[b]);
        }
        match self.line {
            l if l < 0.4 => format!("The {} are winning ground", self.sides[1]),
            l if l > 0.6 => format!("The {} are winning ground", self.sides[0]),
            _ => "Neither side gives way".to_string(),
        }
    }

    /// Whom the player fights for, or could.
    fn allegiance(&self) -> String {
        if let Some(s) = self.sworn {
            return format!("You fight for the {}.", self.sides[s]);
        }
        match self.takes {
            [true, true] => {
                "Either side would have you. Strike one and you fight for the other.".to_string()
            }
            [false, false] => "Neither side would have you.".to_string(),
            [first, _] => {
                let (with, against) = if first { (0, 1) } else { (1, 0) };
                format!(
                    "Only the {} would have you. Strike the {} to join them.",
                    self.sides[with], self.sides[against]
                )
            }
        }
    }

    /// The crossed axes on a map, and whether the pointer is on them.
    pub fn draw(&self, ui: &SkinUi<'_>, p: Pos2, size: f32, hover: Option<Pos2>) -> bool {
        ui.picture(Rect::from_center_size(p, Vec2::splat(size)), ICON, 1.0);
        hover.is_some_and(|h| (h - p).length() < size * 0.5)
    }

    pub fn tip(&self) -> String {
        format!(
            "{}, levels {} to {}. {}.",
            self.name,
            self.levels[0],
            self.levels[1],
            self.news()
        )
    }

    /// The gauge of the line below `top`: who holds how much of the ground.
    fn gauge(&self, ui: &SkinUi<'_>, top: Pos2) {
        let plate = Rect::from_min_size(top - vec2(GAUGE.x * 0.5, 0.0), GAUGE);
        ui.glass_panel(plate, [6.0; 4]);
        let bar =
            Rect::from_center_size(plate.center() + vec2(0.0, 9.0), vec2(GAUGE.x - 28.0, 7.0));
        let split = bar.left() + bar.width() * self.line;
        for (side, from, to) in [(0, bar.left(), split), (1, split, bar.right())] {
            let ground = Rect::from_min_max(pos2(from, bar.top()), pos2(to, bar.bottom()));
            let faded = if self.broken == Some(side) { 0.35 } else { 1.0 };
            ui.picture(ground, &self.cloth[side], faded);
        }
        ui.picture(
            Rect::from_center_size(pos2(split, bar.center().y), vec2(21.0, 21.0)),
            SWORDS,
            1.0,
        );
        let title = match (self.sworn, self.hunted) {
            (Some(s), _) => format!("You fight for the {}", self.sides[s]),
            (None, Some(s)) => format!("The {} hunt you", self.sides[s]),
            (None, None) => self.name.to_string(),
        };
        ui.label(
            plate.center_top() + vec2(0.0, 13.0),
            Align2::CENTER_CENTER,
            &title,
            "small",
        );
        if ui.pointer().is_some_and(|p| plate.contains(p)) {
            let news = self.news();
            let west = format!("Left: {}", self.sides[0]);
            let east = format!("Right: {}", self.sides[1]);
            let sworn = self.allegiance();
            let levels = format!("Levels {} to {}", self.levels[0], self.levels[1]);
            let lines = [
                (levels.as_str(), "quiet"),
                (news.as_str(), "tip"),
                (&west, "quiet"),
                (&east, "quiet"),
                (&sworn, "quiet"),
            ];
            let tip = Tooltip {
                title: self.name,
                title_color: None,
                lines: &lines,
                width: 230.0,
            };
            ui.tooltip(
                ("front-tip", self.name),
                plate.left_top() + vec2(-244.0, 0.0),
                &tip,
            );
        }
    }
}

/// The marks within the minimap's rim (`to` places a spot on it).
pub fn on_minimap(
    ui: &SkinUi<'_>,
    fronts: &[FrontMark<'_>],
    to: &dyn Fn([f32; 2]) -> Option<Pos2>,
    size: f32,
    hover: Option<Pos2>,
    tip: &mut Option<(Pos2, String)>,
) {
    for f in fronts {
        let Some(p) = to(f.at) else { continue };
        if f.draw(ui, p, size, hover) {
            *tip = Some((p, f.tip()));
        }
    }
}

/// The gauge of the front the player stands at, below `top`.
pub fn gauge(ui: &SkinUi<'_>, fronts: &[FrontMark<'_>], me: [f32; 2], top: Pos2) {
    if let Some(f) = fronts.iter().find(|f| flat::dist(f.middle, me) < NEAR_M) {
        f.gauge(ui, top);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_side_of_a_war_has_its_cloth() {
        let data = solvane_base::repo::data();
        let map = solvane_areas::world::WorldMap::load(data, "veridia").unwrap();
        for f in solvane_areas::fronts::Front::load_all(&data.join("world/veridia"), &map).unwrap()
        {
            for s in &f.sides {
                let cloth =
                    solvane_base::repo::game().join(format!("ui/img/map/front_{}.webp", s.faction));
                assert!(cloth.is_file(), "{} is missing", cloth.display());
            }
        }
    }
}
