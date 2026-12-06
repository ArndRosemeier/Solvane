//! The fighting HUD on Engine's moon-glass skin (`game/ui/skin.json`):
//! the player's portrait with health and mana crescents and zeal pips, the
//! target's astrolabe with its con colour, cast bar and target of target,
//! buffs top right, the ability arc with cooldown frost, the cast bar, and
//! the combat log. Drawn from [`CombatView`]; returns the clicked slot.
//!
//! Icons: where `data/looks/items.json` says (`ui/icons/abilities/<class>/<id>.webp`),
//! else the mock's `ui/img/ab_<id>.webp`, else the socket stays empty.

use crate::bodies::con_rgb;
use crate::view::CombatView;
use engine::egui::{pos2, vec2, Color32, Rect};
use engine::prelude::*;
use std::collections::BTreeMap;
use std::path::Path;

const KEYS: [&str; 12] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "="];

/// What the HUD keeps between frames.
pub struct CombatHud {
    skin: UiSkin,
    icons: BTreeMap<String, Option<String>>,
    dir: std::path::PathBuf,
    /// Log lines with their palette style, newest last.
    pub log: Vec<(String, &'static str)>,
    /// Seconds since combat ended (the HUD fades parts out of combat).
    calm_s: f32,
    /// The player's portrait, relative to the skin's folder.
    pub portrait: String,
    /// Where Solvane's icons are (`data/looks/items.json`).
    pub items: Option<crate::items_look::ItemLooks>,
}

impl CombatHud {
    pub fn load(ui_dir: &Path) -> EngineResult<Self> {
        Ok(CombatHud {
            skin: UiSkin::load(ui_dir.join("skin.json"))?,
            icons: BTreeMap::new(),
            dir: ui_dir.to_path_buf(),
            log: vec![],
            calm_s: 99.0,
            portrait: "img/po_player.webp".into(),
            items: None,
        })
    }

    pub fn say(&mut self, line: String, style: &'static str) {
        self.log.push((line, style));
        if self.log.len() > 60 {
            self.log.remove(0);
        }
    }

    fn icon(&mut self, class: &str, ability: &str) -> Option<String> {
        let dir = self.dir.clone();
        let made = self.items.as_ref().map(|l| l.ability_icon(class, ability));
        self.icons
            .entry(ability.to_string())
            .or_insert_with(|| {
                // Solvane's own icons (data/looks/items.json, relative to
                // game/), else the mock's.
                let base = ability.strip_suffix("_zeal").unwrap_or(ability);
                made.and_then(|m| m.strip_prefix("ui/").map(str::to_string))
                    .into_iter()
                    .chain([
                        format!("img/ab_{ability}.webp"),
                        format!("img/ab_{base}.webp"),
                    ])
                    .find(|p| dir.join(p).exists())
            })
            .clone()
    }

    /// Draws the HUD; returns the ability slot clicked, if any.
    pub fn draw(
        &mut self,
        frame: &Frame,
        v: &CombatView,
        class_id: &str,
        held: &[bool],
    ) -> Option<usize> {
        let dt = frame.dt;
        self.calm_s = if v.in_combat { 0.0 } else { self.calm_s + dt };
        let icons: Vec<Option<String>> = v
            .slots
            .iter()
            .map(|s| self.icon(class_id, &s.ability))
            .collect();
        let buff_icons: Vec<String> = v
            .buffs
            .iter()
            .map(|b| {
                b.ability
                    .as_deref()
                    .and_then(|a| self.icon(class_id, a))
                    .unwrap_or_else(|| "img/ab_ward_of_courage.webp".into())
            })
            .collect();
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let w = ui.size().x;
        let cx = w * 0.5;

        // The player.
        let subtitle = format!("{} · level {}", v.class, v.level);
        ui.portrait(
            "me",
            pos2(104.0, 104.0),
            &Portrait {
                image: Some(self.portrait.as_str()),
                radius: 50.0,
                health: v.health,
                power: v.power,
                name: &v.name,
                subtitle: &subtitle,
                threat: v.threatened,
                label: LabelSide::Below,
            },
        );
        if let Some((lit, of)) = v.pips {
            ui.pips(pos2(104.0, 236.0), of, lit);
        }

        // The target.
        if let Some(t) = &v.target {
            let sub = if t.dead {
                "Slain".to_string()
            } else {
                format!("level {} · {}", t.level, t.kind)
            };
            let [r, g, b] = con_rgb(&t.con);
            ui.target(
                "target",
                pos2(cx, 150.0),
                &Target {
                    name: &t.name,
                    name_color: Some(Color32::from_rgb(r, g, b)),
                    subtitle: &sub,
                    image: if t.foe {
                        Some("img/po_gnoll.webp")
                    } else {
                        Some("img/po_player.webp")
                    },
                    health: t.health,
                    cast: t.cast.as_ref().map(|(n, p)| (n.as_str(), *p)),
                    target_of_target: t.target_of_target.as_deref(),
                    arm_deg: 0.0,
                    dead: t.dead,
                },
            );
        }

        // Buffs and debuffs, top right.
        let buffs: Vec<Buff> = v
            .buffs
            .iter()
            .zip(&buff_icons)
            .map(|(b, img)| Buff {
                image: img,
                left: b.left,
                total: b.total.max(0.1),
                warm: b.good,
                label: None,
            })
            .collect();
        if !buffs.is_empty() {
            ui.buffs(
                "buffs",
                ui.at(Anchor::TopRight, vec2(250.0, 52.0)),
                72.0,
                &buffs,
            );
        }

        // The ability arc and the cast bar on it.
        let slots: Vec<AbilitySlot> = v
            .slots
            .iter()
            .enumerate()
            .take(KEYS.len())
            .map(|(i, s)| AbilitySlot {
                image: icons[i].as_deref(),
                key: KEYS[i],
                cooldown_left: s.cooldown_left,
                cooldown_total: s.cooldown_total.max(0.1),
                usable: s.usable,
                pressed: held.get(i).copied().unwrap_or(false),
            })
            .collect();
        let spread = (slots.len() as f32 - 1.0).max(1.0) * 1.4;
        let bar = ui.hotbar(
            "abilities",
            &Hotbar {
                center: pos2(cx, 2280.0),
                radius: 1500.0,
                spread_deg: spread,
                slots: &slots,
                gcd: v.gcd,
                cast: v.cast.as_ref().map(|(n, p)| (n.as_str(), *p)),
            },
        );
        if let Some(i) = bar.hovered {
            let s = &v.slots[i];
            let q = format!(
                "{} · {}{}",
                if s.cast_s > 0.0 {
                    format!("{} s cast", s.cast_s)
                } else {
                    "Instant".into()
                },
                if s.cooldown_total > 0.0 {
                    format!("{} s cooldown", s.cooldown_total)
                } else {
                    "no cooldown".into()
                },
                if s.range_m > 6.0 {
                    format!(" · {} m", s.range_m)
                } else {
                    String::new()
                }
            );
            let mut lines = vec![(q.as_str(), "quiet")];
            if !s.note.is_empty() {
                lines.push((s.note.as_str(), "tip"));
            }
            ui.tooltip(
                ("ability", i),
                bar.hovered_at + vec2(-130.0, -190.0),
                &Tooltip {
                    title: &s.name,
                    title_color: None,
                    lines: &lines,
                    width: 280.0,
                },
            );
        }
        if v.auto_attack {
            ui.label(
                pos2(cx, 900.0 - 150.0),
                engine::egui::Align2::CENTER_CENTER,
                "Attacking",
                "small",
            );
        }

        // The combat log: in combat and a while after.
        if self.calm_s < 12.0 && !self.log.is_empty() {
            let tail: Vec<(&str, &str)> = self
                .log
                .iter()
                .rev()
                .take(7)
                .rev()
                .map(|(t, s)| (t.as_str(), *s))
                .collect();
            ui.log(
                Rect::from_min_size(pos2(24.0, 900.0 - 24.0 - 150.0), vec2(360.0, 150.0)),
                &tail,
            );
        }
        bar.clicked
    }
}
