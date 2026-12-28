//! The voice signs on the HUD: one on each friend's frame, lit while they
//! talk (a click silences them for this player alone), and the player's own
//! microphone under their portrait.

use crate::combat_hud::{orders_button, party_row};
use crate::options::{Mic, Voice};
use crate::view::PartyView;
use crate::voice_chat::{Own, VoiceChat};
use engine::egui::{pos2, vec2, Pos2, Rect};
use engine::prelude::{Frame, UiSkin};
use engine::ui_skin::{Glyph, Hit, SkinUi, Tooltip};

const MICROPHONE: &str = "icons/menu/voice.webp";
const SILENCED: &str = "icons/menu/voice_off.webp";
/// The pictures drawn here (`tools/icons/voice_signs.py`), for the loading screen to read.
pub(crate) const IMAGES: [&str; 2] = [MICROPHONE, SILENCED];

/// Where the player's own microphone sits: left of their portrait. (On its
/// right are the meditation beads and the field guide.)
const OWN: Pos2 = pos2(24.0, 157.0);
const OWN_RADIUS: f32 = 17.0;
const FRIEND_RADIUS: f32 = 14.0;

/// Draws the signs and does what a click on one asks. `key`: the talk key's name.
pub fn draw(frame: &Frame, skin: &UiSkin, party: &[PartyView], voices: &mut VoiceChat, o: &Voice, key: &str) {
    let ui = frame.ui.skin(skin, frame.time).design_height(900.0);
    for (i, m) in party.iter().take(3).enumerate().filter(|(_, m)| !m.companion) {
        let silenced = voices.silenced(&m.name);
        let loud = voices.talking(m.unit).filter(|_| !silenced);
        let line = match (silenced, loud) {
            (true, _) => "You do not hear them. Click to listen again.",
            (_, Some(_)) => "Talking. Click to silence them, for you alone.",
            _ => "Click to silence them, for you alone.",
        };
        if sign(&ui, ("voice", m.unit), orders_button(party_row(i)), FRIEND_RADIUS, silenced, loud, &m.name, line).clicked {
            voices.silence(&m.name);
        }
    }
    let own = voices.own(o);
    let hold = format!("Hold {key} to talk. Click to shut it.");
    let line = match own {
        Own::Hidden => return,
        Own::Shut => "Shut: nobody hears you. Click to open it.",
        Own::Quiet if o.microphone == Mic::Hold => hold.as_str(),
        Own::Quiet => "Friends hear you when you speak. Click to shut it.",
        Own::Opening => "Opening...",
        Own::Talking(_) => "Friends hear you now.",
        Own::Broken => voices.problem().unwrap_or_default(),
    };
    let loud = if let Own::Talking(l) = own { Some(l) } else { None };
    let off = matches!(own, Own::Shut | Own::Broken);
    if sign(&ui, ("voice", usize::MAX), OWN, OWN_RADIUS, off, loud, "Your microphone", line).clicked {
        voices.shut = !voices.shut;
    }
}

/// A microphone in a brass ring, lit with a glow as wide as the voice is loud.
#[allow(clippy::too_many_arguments)]
fn sign(ui: &SkinUi, id: (&str, usize), at: Pos2, radius: f32, off: bool, loud: Option<f32>, title: &str, line: &str) -> Hit {
    let picture = Glyph::Image(if off { SILENCED } else { MICROPHONE });
    let grown = radius + loud.unwrap_or(0.0) * 4.0;
    let hit = ui.round_toggle(id, at, grown, picture, "", loud.is_some());
    if let Some(p) = ui.pointer().filter(|_| hit.hovered) {
        let tip = Tooltip { title, title_color: None, lines: &[(line, "tip")], width: 250.0 };
        ui.tooltip((id, "tip"), p + vec2(14.0, 20.0), &tip);
    }
    hit
}

/// The place of the player's own sign, for the layout's test.
pub fn own_bounds() -> Rect {
    Rect::from_center_size(OWN, vec2(1.0, 1.0) * 2.0 * (OWN_RADIUS + 4.0))
}
