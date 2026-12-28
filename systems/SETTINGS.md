# Settings (the player's options)

The Settings screen opens from the game menu (Escape) and from the title screen's **Settings**
plate. Code: `game/src/options.rs` (the values, the file, applying them to Engine) and
`game/src/options_ui.rs` (the screen on the moon-glass skin, and `Prefs`, which `main.rs` shares
between the title, the front end and the world).

## Where they are kept

`options.json` beside the saves (`default_save_root()`: `%APPDATA%\Solvane` on Windows). Saved when
the screen closes (Done or Escape) and when Ctrl+Enter flips full screen. A missing file means the
defaults; a file that cannot be read or holds a bad value stops the game with a message naming the
file and the value (no silent fallback: fix it or delete the file). Test runs (`ENGINE_VERIFY`,
`SOLVANE_DEMO`) play on the defaults, in a window, and keep nothing unless `SOLVANE_OPTIONS=<file>`
is set.

The game starts borderless full screen (Arnd, 2026-12-11) unless the player chose a window
(`display.windowed`); the window opens full screen at once (Engine `Settings::fullscreen`). The old
`display.fullscreen` key (off by default before 0.279) is read and ignored, so everyone starts full
screen once.
`ENGINE_*` variables stay debug overrides on top; the game never depends on them.

## Pages

| Page | Settings | Engine |
| --- | --- | --- |
| Display | Full screen (default) / window (also Ctrl+Enter), vertical sync; live window size, 3D size, fps | `set_fullscreen`, `set_vsync` |
| Graphics | Quality (Low..Ultra), TAA, render scale 50-100 %, automatic resolution (hold off/30/60/90/120/144 fps, default 60), lowest render scale (default 80 %), stored ground (default on, about 225 MB of video memory) | `set_quality`, `set_taa`, `set_render_scale`, `set_target_fps`, `set_min_render_scale`, `set_ground_store` |
| Sound | Master, Music (soundtrack), Bard songs, Effects, Ambience, Interface | master + bus volumes, per-voice levels |
| Voice | Microphone: off, hold a key (default, V), always on; which microphone; friends' volume; "Say something", which records four seconds and plays them back | `Microphone`, `Bus::Voice` |
| Controls | Mouse look speed, invert mouse, every key (click, then press a key; a key already used swaps) | game input |
| Interface | Damage and healing numbers, frame rate in the corner, onboarding tips for all characters | |

Automatic resolution lowers the render scale first (down to the lowest render scale), then LOD,
then GI and AO, and brings them back when the frame rate has room. The render scale slider is the
most it draws at. The 0.8 floor comes from 4K tests: at 0.67 the picture went soft and hair dithered.

## Sound levels

A slider at `k` is a gain of `k²` (half way sounds about half as loud), on top of the game's own
mix (`data/sounds.json` `mix`, `data/soundtrack.json`, `data/music.json`):

- Master: Engine's master volume.
- Effects, Ambience, Interface: their bus (`Sounds::mix`, every frame).
- Music: the soundtrack's voices (`Soundtrack::set_level`); the music bus itself stays at the mix.
- Bard songs: every weave's voice (`BardMusic::set_level`), yours and friends'.
- Town musicians: gone with the town bands (0.254, Arnd's NPC rule in `data/townsfolk.json`).
  An older options file's `sound.musicians` still loads and is dropped on the next save.

Test runs stay mute (`SOLVANE_MUTE`, Engine's mute) whatever the levels say.

## Voice

`game/src/voice_chat.rs` (how it travels: [Party voice](../docs/ARCHITECTURE.md#party-voice)). The
microphone is open only while a friend is in the world: from the first press of the talk key until
two minutes after the last, or all the time with "always on". The try-out opens it for four seconds,
also without a friend. A muted run never opens it and hears a made-up voice. An options file from
before voice whose player had put something on V keeps it, and the talk key takes the first free of
Y, T, P, 9 and 0 (`Controls::make_room`).

## Keys

`data/ui.json` supplies the label and physical key for each `options::Action`. At startup
`install_bindings` validates the complete table and caches it in a `OnceLock` before applying
player overrides. `Controls::keys()` gives the
`Keys` in force. Fixed: Escape (menu, clear target), Ctrl+Enter, F10 and Shift+F10 (a screenshot, with and without the HUD: `game/src/screenshots.rs`, saved in `Pictures/Solvane` or `SOLVANE_SCREENSHOTS`; a shutter sound, `ui.shutter`, and a notice over the UI confirm each), Ctrl+Shift+F12 (the cheat menu, CHEATS.md), the mouse. The
arrow keys walk too unless an action is bound to Up or Down. A new action needs a line in
`Action`, a row in `controls.keyboard_mouse` and the call site reading `keys.get(Action::...)`. Ability keys
are eight, one per slot of the action bar shown (`systems/ACTION_BARS.md`).

Every window names its key in its title ("Augments (K)", `top_bar::titled`) and has a button in
the top bar (`game/src/top_bar.rs`) with the key under it, both from the keys in force. Settings
has its own key (O): opened by it or by its button, Done goes back to play; from the game menu,
back to the menu. A new window: a `top_bar::Window`, an icon (`tools/icons/menu.json`), and its
title through `titled`.

## Shots

`SOLVANE_DEMO=title SOLVANE_TITLE_PICK=none SOLVANE_OPTIONS_SHOT=all` shows the screen over the
title and turns a page every 3 s (`=sound` etc. holds one page); `SOLVANE_TITLE_PICK=settings`
picks the plate at 12 s.
