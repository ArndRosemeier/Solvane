//! The Voice page: when the microphone is heard, which one it is, how loud
//! friends are, and a try-out that plays back what friends would hear.

use crate::options::{Action, Mic, Options};
use crate::voice_chat::{Names, TryOut, VoiceChat};
use engine::egui::{pos2, vec2, Align2, Rect};
use engine::ui_skin::{ButtonKind, SkinUi};

/// Microphones the list has room for.
const LISTED: usize = 9;
const ROW: f32 = 34.0;

pub(super) fn page(ui: &SkinUi, o: &mut Options, voices: &mut VoiceChat, left: f32, right: f32, top: f32, col_w: f32) {
    let key = o.controls.keys().get(Action::Voice).as_str().to_string();
    let v = &mut o.voice;
    let label = |x: f32, y: f32, text: &str, style: &str| {
        ui.label(pos2(x, y), Align2::LEFT_TOP, text, style);
    };
    let wide = |x: f32, y: f32, h: f32| Rect::from_min_size(pos2(x, y), vec2(col_w, h));

    label(left, top, "Your microphone", "caption");
    const WHEN: [Mic; 3] = [Mic::Off, Mic::Hold, Mic::Open];
    let mut at = WHEN.iter().position(|m| *m == v.microphone).unwrap_or(1);
    if ui.choice("opt_mic", wide(left, top + 22.0, 34.0), &["Off", "Hold a key", "Always on"], &mut at) {
        v.microphone = WHEN[at];
    }
    let hold = format!("Friends hear you while you hold {key} (Controls has the key).");
    let lines = match v.microphone {
        Mic::Off => ["Friends never hear you. You still hear them.", ""],
        Mic::Hold => [hold.as_str(), "It works in co-op, once a friend is in your world."],
        Mic::Open => ["Friends hear you whenever you speak, never the room.", "Wear headphones, or they hear themselves."],
    };
    for (i, line) in lines.iter().enumerate() {
        label(left, top + 64.0 + 18.0 * i as f32, line, "quiet");
    }

    let mut k = v.friends;
    let said = format!("{:.0} %", k * 100.0);
    if ui.slider("opt_friends", wide(left, top + 126.0, 44.0), "Friends' voices", &said, &mut k, 0.0..=1.0) {
        v.friends = (k * 100.0).round() / 100.0;
    }
    label(left, top + 178.0, "The sign on a friend's frame silences only them.", "quiet");

    try_out(ui, voices, left, top + 226.0, col_w);
    microphones(ui, &mut v.device, voices, right, top, col_w);
}

/// Say something, and hear it as friends would.
fn try_out(ui: &SkinUi, voices: &mut VoiceChat, x: f32, y: f32, w: f32) {
    let row = |y: f32, h: f32| Rect::from_min_size(pos2(x, y), vec2(w, h));
    ui.label(pos2(x, y), Align2::LEFT_TOP, "Try it", "caption");
    let (button, line, kind) = match voices.trying() {
        TryOut::No => ("Say something", "It listens for four seconds, then plays it back.", ButtonKind::Normal),
        TryOut::Listening(0.0) => ("Stop", "Opening the microphone...", ButtonKind::Primary),
        TryOut::Listening(_) => ("Stop", "Say something now...", ButtonKind::Primary),
        TryOut::Playing => ("Stop", "This is how friends hear you.", ButtonKind::Primary),
    };
    if ui.button("opt_try", row(y + 24.0, 40.0), button, kind, true).clicked {
        voices.try_out();
    }
    ui.label(pos2(x, y + 74.0), Align2::LEFT_TOP, line, "body");
    if voices.trying() != TryOut::No {
        ui.notched_bar(row(y + 104.0, 12.0), voices.level(), 10);
    }
    if let Some(why) = voices.problem() {
        ui.paragraph_colored(pos2(x, y + 126.0), w, why, "body", ui.skin().color("bad"));
    }
}

/// Which microphone: the system's choice, or one by name.
fn microphones(ui: &SkinUi, device: &mut Option<String>, voices: &mut VoiceChat, x: f32, y: f32, w: f32) {
    ui.label(pos2(x, y), Align2::LEFT_TOP, "Which microphone", "caption");
    let live = voices.live().map(str::to_owned);
    let mut rows: Vec<(Option<String>, String)> = vec![(None, "The system's choice".into())];
    let mut line = None;
    let there = match voices.names() {
        Names::Are(names) => names.clone(),
        Names::Asking => {
            line = Some("Looking for microphones...".to_string());
            vec![]
        }
        Names::Unknown(why) => {
            line = Some(why.clone());
            vec![]
        }
    };
    if there.is_empty() && line.is_none() {
        line = Some("There is no microphone on this computer.".into());
    }
    // One chosen before stays on the list while it is unplugged.
    if let Some(d) = device.as_ref().filter(|d| !there.contains(d)) {
        rows.push((Some(d.clone()), format!("{d} (not there now)")));
    }
    rows.extend(there.into_iter().map(|n| (Some(n.clone()), n)));
    rows.truncate(LISTED);
    let mut at = y + 22.0;
    for (i, (name, shown)) in rows.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x, at), vec2(w, ROW - 4.0));
        let kind = if name == device { ButtonKind::Primary } else { ButtonKind::Normal };
        if ui.button(("opt_device", i), r, "", kind, true).clicked {
            *device = name.clone();
        }
        let in_use = live.is_some() && live == *name;
        let text = crate::combat_hud::hud_name(ui, shown, w - 28.0);
        let style = if in_use { "value" } else { "body" };
        ui.label(pos2(r.min.x + 14.0, r.center().y), Align2::LEFT_CENTER, &text, style);
        at += ROW;
    }
    if let Some(line) = line {
        ui.paragraph(pos2(x, at + 6.0), w, &line, "quiet");
    }
}
