//! The top bar: one small button per game window on a brass rail between
//! the player's portrait and the compass (Engine `ui.menu_bar`), so nobody
//! has to learn the keys. Each button shows the window's key under it and
//! "Name (Key)" in its tooltip, and each window names its key in its title
//! too (`titled`), so the keys are learnt by the way. Keys follow the
//! Settings (options.json).
//!
//! A new window: add a `Window`, its icon motif to `tools/icons/menu.json`
//! (`python tools/icons/make_menu_icons.py --only <id>` paints
//! `ui/icons/menu/<id>.webp`), and open it where main.rs handles
//! `TopBar::draw`'s answer.

use crate::options::{Action, Keys};
use engine::egui::{pos2, vec2, Rect, Vec2};
use engine::prelude::*;
use std::path::Path;

/// The windows the top bar opens, in the order it shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Window {
    Inventory,
    Journal,
    Wonders,
    Map,
    Augments,
    ActionBars,
    Settings,
    Gate,
    Menu,
}

impl Window {
    pub const ALL: [Window; 9] = [
        Window::Inventory,
        Window::Journal,
        Window::Wonders,
        Window::Map,
        Window::Augments,
        Window::ActionBars,
        Window::Settings,
        Window::Gate,
        Window::Menu,
    ];

    /// The id of its icon (`ui/icons/menu/<id>.webp`, `tools/icons/menu.json`).
    pub fn id(self) -> &'static str {
        match self {
            Window::Inventory => "inventory",
            Window::Journal => "journal",
            Window::Wonders => "wonders",
            Window::Map => "map",
            Window::Augments => "augments",
            Window::ActionBars => "action_bars",
            Window::Settings => "settings",
            Window::Gate => "gate",
            Window::Menu => "menu",
        }
    }

    /// Its name, as its title and the tooltip say it.
    pub fn name(self) -> &'static str {
        match self {
            Window::Inventory => "Inventory",
            Window::Journal => "Quests & factions",
            Window::Wonders => "Wonders",
            Window::Map => "Map",
            Window::Augments => "Augments & masteries",
            Window::ActionBars => "Action bars",
            Window::Settings => "Settings",
            Window::Gate => "Gate",
            Window::Menu => "Game menu",
        }
    }

    /// The icon, relative to the UI folder.
    pub fn icon(self) -> String {
        format!("icons/menu/{}.webp", self.id())
    }

    /// The key action that opens it (the game menu's Escape is fixed).
    pub fn action(self) -> Option<Action> {
        match self {
            Window::Inventory => Some(Action::Inventory),
            Window::Journal => Some(Action::Journal),
            Window::Wonders => Some(Action::Wonders),
            Window::Map => Some(Action::Map),
            Window::Augments => Some(Action::Augments),
            Window::ActionBars => Some(Action::ActionBars),
            Window::Settings => Some(Action::Settings),
            Window::Gate => Some(Action::Gate),
            Window::Menu => None,
        }
    }

    /// The key's name as players read it ("K", "Esc").
    pub fn key(self, keys: &Keys) -> String {
        match (self, self.action()) {
            (Window::Menu, _) => "Esc".to_string(),
            (_, Some(a)) => key_name(keys.get(a)),
            (_, None) => String::new(),
        }
    }
}

/// A key's name as players read it.
pub fn key_name(k: Key) -> String {
    k.as_str().to_string()
}

/// A window title with its key: "Augments (K)".
pub fn titled(name: &str, key: &str) -> String {
    if key.is_empty() {
        name.to_string()
    } else {
        format!("{name} ({key})")
    }
}

/// The bar. Its icons are checked at start: a missing one is an error.
pub struct TopBar;

impl TopBar {
    /// `ui` is the game's UI folder (the skin's folder, with the icons).
    pub fn new(ui: &Path) -> EngineResult<TopBar> {
        for w in Window::ALL {
            let p = ui.join(w.icon());
            if !p.is_file() {
                return Err(EngineError::InvalidValue(format!(
                    "the top bar's icon for {} is missing: {} (tools/icons/make_menu_icons.py makes it)",
                    w.name(),
                    p.display()
                )));
            }
        }
        Ok(TopBar)
    }

    /// Draws the bar with the windows `shown` (window, open now); returns
    /// the window whose button was clicked.
    pub fn draw(
        &self,
        frame: &Frame,
        skin: &UiSkin,
        keys: &Keys,
        shown: &[(Window, bool)],
    ) -> Option<Window> {
        let ui = frame.ui.skin(skin, frame.time).design_height(900.0);
        let icons_paths: Vec<String> = shown.iter().map(|(w, _)| w.icon()).collect();
        let key_names: Vec<String> = shown.iter().map(|(w, _)| w.key(keys)).collect();
        let icons: Vec<MenuIcon> = shown
            .iter()
            .zip(&icons_paths)
            .zip(&key_names)
            .map(|(((w, open), icon), key)| MenuIcon {
                glyph: Glyph::Image(icon),
                name: w.name(),
                key,
                open: *open,
            })
            .collect();
        let layout = layout(icons.len(), ui.size().x);
        let hit = ui.menu_bar("top_bar", &layout, &icons);
        hit.clicked.map(|i| shown[i].0)
    }
}

/// Where the buttons go on a screen `width` design units wide (900 high):
/// right of the portrait (it ends near x 190) and left of the middle, along
/// the top edge (the target frame hangs under it, `combat_hud::TARGET_Y`).
pub fn layout(n: usize, width: f32) -> MenuBarLayout {
    let compass_left = width * 0.5 - 172.0;
    MenuBarLayout::fit(
        n,
        214.0,
        compass_left.max(214.0 + 40.0 * n as f32),
        30.0,
        16.0,
    )
}

/// Where a page may begin: under the top bar with its key letters, and the
/// edge a book's binding has round its pages.
const BAR_END: f32 = 80.0;

/// The place of a page that wants `want` design units on a screen of
/// `screen`: in the middle, under the top bar (it stays in reach while a page
/// is open), and no larger than fits.
pub fn page(screen: Vec2, want: Vec2) -> Rect {
    const EDGE: f32 = 16.0;
    let size = want.min(screen - vec2(2.0 * EDGE, BAR_END + EDGE));
    let top = ((screen.y - size.y) * 0.5).max(BAR_END);
    Rect::from_min_size(pos2((screen.x - size.x) * 0.5, top), size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_lies_under_the_top_bar_and_inside_the_screen() {
        for width in [1200.0, 1440.0, 1600.0, 2100.0] {
            let screen = vec2(width, 900.0);
            for want in [vec2(1200.0, 770.0), vec2(380.0, 300.0), vec2(2400.0, 1200.0)] {
                let r = page(screen, want);
                assert!(Rect::from_min_size(pos2(0.0, BAR_END), screen - vec2(0.0, BAR_END)).contains_rect(r), "{r:?}");
                assert!((r.center().x - width * 0.5).abs() < 0.01);
            }
        }
        let bar = layout(9, 1600.0);
        let (keys, binding) = (3.0 + 14.0, 14.0);
        assert!(bar.at(0).y + bar.radius + keys + binding <= BAR_END);
    }

    #[test]
    fn every_window_has_a_name_and_icon_and_a_bound_key() {
        let keys = crate::options::Options::default().controls.keys();
        for w in Window::ALL {
            assert!(!w.name().is_empty());
            assert!(w.icon().ends_with(".webp"));
            let k = w.key(&keys);
            assert!(!k.is_empty(), "{w:?} has no key");
        }
        assert_eq!(Window::Augments.key(&keys), "K");
        assert_eq!(Window::Menu.key(&keys), "Esc");
        assert_eq!(titled("Augments", "K"), "Augments (K)");
    }

    #[test]
    fn the_bar_stays_between_portrait_and_compass() {
        for width in [1600.0_f32, 1440.0, 2100.0] {
            let l = layout(8, width);
            assert!(l.at(0).x - l.radius >= 214.0 - 0.01);
            assert!(
                l.at(7).x + l.radius <= width * 0.5 - 172.0 + 0.01,
                "{width}"
            );
        }
    }
}
