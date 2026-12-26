//! Every glow channel the game drives, in one place.
//!
//! A glow channel (`SurfaceMaterial::on_glow_channel`, `World::set_glow_channel`)
//! is shared by every mesh on it, all over the world: two systems that set the
//! same channel fight each other every frame, and whatever wears it flickers
//! between their two looks. (The enchanted gear's sheen once took 14, the
//! channel of the open houses' daylit panes, and the windows of Oakhaven
//! flickered.) Give a new user its own channel here, never a number of its own.

use engine::settlement::draw::{DAYLIGHT_GLOW_CHANNEL, NIGHT_WINDOW_GLOW_CHANNEL};

/// What glows on a night reef: hardly by day, in full in the dark.
pub const NIGHT_REEF: u8 = 8;
/// A treasure seeker's blade warms as treasure comes near (the local
/// player's own cue).
pub const TREASURE_SEEKER: u8 = 9;
/// The slow change of hue shared by enchanted gear's finishes.
pub const GEAR_SHEEN: u8 = 10;
/// The bell of the Keep's library tolls.
pub const KEEP_TOLL: u8 = 11;
/// A cold light runs through the goblets of the Keep's hall.
pub const KEEP_TOAST: u8 = 12;
/// Lamp light in the houses' windows, on as the day goes (Engine's town windows).
pub const LAMPLIT_WINDOWS: u8 = NIGHT_WINDOW_GLOW_CHANNEL;
/// Daylight in the panes of the open buildings, seen from inside (Engine's town windows).
pub const DAYLIT_PANES: u8 = DAYLIGHT_GLOW_CHANNEL;

/// Every channel above with what it is for.
pub const ALL: [(&str, u8); 7] = [
    ("night reef", NIGHT_REEF),
    ("treasure seeker", TREASURE_SEEKER),
    ("gear sheen", GEAR_SHEEN),
    ("keep toll", KEEP_TOLL),
    ("keep toast", KEEP_TOAST),
    ("lamplit windows", LAMPLIT_WINDOWS),
    ("daylit panes", DAYLIT_PANES),
];

#[test]
fn every_glow_channel_has_one_user() {
    let max = engine::mesh::GLOW_CHANNELS as u8;
    for (i, (name, channel)) in ALL.iter().enumerate() {
        assert!(
            (1..max).contains(channel),
            "{name}: channel {channel} is not 1..{max}"
        );
        for (other, c) in &ALL[i + 1..] {
            assert_ne!(
                channel, c,
                "{name} and {other} share glow channel {channel}"
            );
        }
    }
}
